//! Versioned UTF-8 records in a Rust-only XDG directory. Names never form paths.
use crate::rooms::{Stay, Zone};
use crate::world::{Face, Game, START, V};
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Read, Write};
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
#[cfg(windows)]
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

const SETTINGS: &str = "settings.ciel";
const NORMAL_MOTION: &str = "CIEL SETTINGS 1\nreduce_motion=false\n";
const REDUCED_MOTION: &str = "CIEL SETTINGS 1\nreduce_motion=true\n";
const SESSION: &str = "session.ciel";
const PROFILE: &str = "CIEL PROFILE 1";
const HOTEL_PROFILE: &str = "CIEL PROFILE 3";
const CITY_PROFILE: &str = "CIEL PROFILE 4";
const STUDIO_PROFILE: &str = "CIEL PROFILE 5";
const REPAIR_PROFILE: &str = "CIEL PROFILE 7";
const VIDEO_PROFILE: &str = "CIEL PROFILE 6";
const MAX_BYTES: u64 = 1024;
pub const MAX_NAME: usize = 16;

#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    // Preserve the exact bytes for verify and compare-and-swap until the next save.
    legacy_interior: bool,
    pub id: u64,
    pub name: String,
    pub pos: V,
    pub face: Face,
    pub stay: Stay,
}

fn invalid() -> io::Error {
    io::Error::new(
        ErrorKind::InvalidData,
        "Format ou contenu de sauvegarde invalide",
    )
}

fn random_id() -> io::Result<u64> {
    let mut bytes = [0; 8];
    #[cfg(unix)]
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    #[cfg(windows)]
    {
        #[link(name = "bcrypt")]
        extern "system" {
            fn BCryptGenRandom(
                algorithm: *mut std::ffi::c_void,
                buffer: *mut u8,
                len: u32,
                flags: u32,
            ) -> i32;
        }
        let status = unsafe {
            BCryptGenRandom(
                std::ptr::null_mut(),
                bytes.as_mut_ptr(),
                bytes.len() as u32,
                2,
            )
        };
        if status != 0 {
            return Err(io::Error::other(format!("BCryptGenRandom : {status:#x}")));
        }
    }
    Ok(u64::from_ne_bytes(bytes))
}

pub fn name_char(c: char) -> bool {
    matches!(c, 'a'..='z' | 'A'..='Z' | '0'..='9' | ' ' | '-' | '_' | '.' | '\'' | '’' |
        'À'..='Ö' | 'Ø'..='ö' | 'ø'..='ÿ' | 'Œ' | 'œ' | 'Ÿ')
}

fn valid_name(name: &str) -> bool {
    name.trim() == name
        && (1..=MAX_NAME).contains(&name.chars().count())
        && name.chars().all(name_char)
        && name.chars().any(char::is_alphanumeric)
}

// Same two lists as Godot's data/pseudo_blacklist.json, applied on creation only.
pub fn check_new_name(name: &str, profiles: &[Profile]) -> Result<(), &'static str> {
    if !valid_name(name) {
        return Err("Saisis un pseudo avec au moins une lettre ou un chiffre.");
    }
    if profiles
        .iter()
        .any(|p| p.name.to_lowercase() == name.to_lowercase())
    {
        return Err("Ce pseudo existe déjà. Choisis-en un autre.");
    }
    let folded: String = name
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            _ => c,
        })
        .collect();
    let words = folded.split(|c: char| !c.is_ascii_alphanumeric());
    let compact = words.clone().collect::<String>();
    let blocked = |word: &str| {
        matches!(
            word.trim_matches(|c: char| c.is_ascii_digit()),
            "admin"
                | "administrateur"
                | "moderateur"
                | "connard"
                | "connasse"
                | "encule"
                | "salope"
                | "putain"
                | "pute"
                | "fdp"
                | "merde"
                | "fuck"
                | "shit"
                | "bitch"
        )
    };
    if matches!(
        compact.trim_matches(|c: char| c.is_ascii_digit()),
        "administrator" | "moderator" | "superadmin" | "root" | "hitler" | "adolfhitler" | "nazi"
    ) || blocked(&compact)
        || words.into_iter().any(blocked)
    {
        return Err("Ce pseudo n'est pas autorisé.");
    }
    Ok(())
}

impl Profile {
    fn encode(&self) -> String {
        let face = match self.face {
            Face::Down => "down",
            Face::Up => "up",
            Face::Left => "left",
            Face::Right => "right",
        };
        if self.legacy_interior {
            return format!(
                "CIEL PROFILE 2\nroom={}\nid={:016x}\nname={}\nx={}\ny={}\nface={face}\n",
                self.stay.zone.map().id,
                self.id,
                self.name,
                self.pos.0,
                self.pos.1
            );
        }
        let (version, extra) = if self.stay == Stay::default() {
            (PROFILE, String::new())
        } else {
            let Stay {
                zone,
                reserved,
                clues,
                repaired,
                progress,
            } = self.stay;
            let room = zone.map().id;
            let mut fields =
                format!("room={room}\nreserved={reserved}\nclues={clues}\nrepaired={repaired}\n");
            if progress == 0 && matches!(zone, Zone::Place | Zone::Hall | Zone::Local) {
                (HOTEL_PROFILE, fields)
            } else {
                fields.push_str(&format!("progress={progress}\n"));
                (
                    if progress & crate::activities::Task::Repair.bit() != 0 {
                        REPAIR_PROFILE
                    } else if progress & crate::activities::Task::Video.bit() != 0 {
                        VIDEO_PROFILE
                    } else if zone == Zone::Web || progress >= 4096 {
                        STUDIO_PROFILE
                    } else {
                        CITY_PROFILE
                    },
                    fields,
                )
            }
        };
        format!(
            "{version}\nid={:016x}\nname={}\nx={}\ny={}\nface={face}\n{extra}",
            self.id, self.name, self.pos.0, self.pos.1
        )
    }

    fn decode(text: &str, game: &Game) -> io::Result<Self> {
        let mut lines = text.lines();
        let mut field = |key: &str| {
            lines
                .next()
                .and_then(|line| line.strip_prefix(key))
                .ok_or_else(invalid)
        };
        let version = field("")?;
        let legacy = if version == "CIEL PROFILE 2" {
            match Zone::parse(field("room=")?) {
                Some(zone @ (Zone::A | Zone::Hall | Zone::School | Zone::Ctf)) => Some(zone),
                _ => return Err(invalid()),
            }
        } else {
            None
        };
        if legacy.is_none()
            && version != PROFILE
            && version != HOTEL_PROFILE
            && version != CITY_PROFILE
            && version != STUDIO_PROFILE
            && version != VIDEO_PROFILE
            && version != REPAIR_PROFILE
        {
            return Err(invalid());
        }
        let id = u64::from_str_radix(field("id=")?, 16).map_err(|_| invalid())?;
        let name = field("name=")?.to_owned();
        let x = field("x=")?.parse().map_err(|_| invalid())?;
        let y = field("y=")?.parse().map_err(|_| invalid())?;
        let face = match field("face=")? {
            "up" => Face::Up,
            "down" => Face::Down,
            "left" => Face::Left,
            "right" => Face::Right,
            _ => return Err(invalid()),
        };
        let stay = if let Some(zone) = legacy {
            Stay {
                zone,
                ..Stay::default()
            }
        } else if version == PROFILE {
            Stay::default()
        } else {
            Stay {
                zone: Zone::parse(field("room=")?).ok_or_else(invalid)?,
                reserved: field("reserved=")?.parse().map_err(|_| invalid())?,
                clues: field("clues=")?.parse().map_err(|_| invalid())?,
                repaired: field("repaired=")?.parse().map_err(|_| invalid())?,
                progress: if matches!(
                    version,
                    CITY_PROFILE | STUDIO_PROFILE | VIDEO_PROFILE | REPAIR_PROFILE
                ) {
                    field("progress=")?.parse().map_err(|_| invalid())?
                } else {
                    0
                },
            }
        };
        let p = Self {
            legacy_interior: legacy.is_some(),
            stay,
            id,
            name,
            pos: V(x, y),
            face,
        };
        // Require an exact round trip, including the final newline. Never drop
        // unknown fields from a newer document when saving an older profile.
        let room;
        let map = if stay.zone == game.stay.zone {
            game
        } else {
            room = Game::in_zone(stay.zone);
            &room
        };
        if !stay.valid()
            || !valid_name(&p.name)
            || !map.valid_saved_position(
                p.pos,
                !matches!(version, STUDIO_PROFILE | VIDEO_PROFILE | REPAIR_PROFILE),
            )
            || p.encode() != text
        {
            return Err(invalid());
        }
        Ok(p)
    }
}

fn filename(id: u64) -> String {
    format!("profil-{id:016x}.ciel")
}

pub(crate) fn read(path: &Path) -> io::Result<Option<String>> {
    match fs::symlink_metadata(path) {
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err),
        Ok(meta) if !meta.is_file() || meta.len() > MAX_BYTES => return Err(invalid()),
        _ => {}
    }
    let mut text = String::new();
    File::open(path)?
        .take(MAX_BYTES + 1)
        .read_to_string(&mut text)?;
    if text.len() as u64 > MAX_BYTES {
        return Err(invalid());
    }
    Ok(Some(text))
}

// A temporary file in the same directory keeps the old file readable until
// the final rename. The writer callback lets tests simulate a partial write.
fn replace(path: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    let tmp = path.with_extension(format!("{:016x}.tmp", random_id()?));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o600);
    let mut file = options.open(&tmp)?;
    let result = write(&mut file).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

pub struct Store(pub PathBuf);

impl Store {
    pub fn local() -> io::Result<Self> {
        let absolute = |key| {
            std::env::var_os(key)
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
        };
        #[cfg(windows)]
        let root = absolute("LOCALAPPDATA")
            .ok_or_else(|| io::Error::other("Dossier LocalAppData introuvable"))?;
        #[cfg(unix)]
        let root = absolute("XDG_DATA_HOME")
            .or_else(|| absolute("HOME").map(|p| p.join(".local/share")))
            .ok_or_else(|| io::Error::other("Dossier personnel introuvable"))?;
        Ok(Self(root.join("console-ciel-rust")))
    }

    // Only replace the exact record previously validated by the caller.
    // flock serializes writers from two running instances on Linux.
    pub(crate) fn commit(&self, name: &str, old: Option<&str>, new: &str) -> io::Result<()> {
        #[cfg(unix)]
        use std::os::fd::AsRawFd;
        #[cfg(unix)]
        extern "C" {
            fn flock(fd: i32, operation: i32) -> i32;
        }
        fs::create_dir_all(&self.0)?;
        #[cfg(windows)]
        let _lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .share_mode(0)
            .open(self.0.join("writer.lock"))?;
        #[cfg(unix)]
        let dir = File::open(&self.0)?;
        // LOCK_EX | LOCK_NB. Dropping dir releases the lock, even on failure.
        #[cfg(unix)]
        if unsafe { flock(dir.as_raw_fd(), 2 | 4) } != 0 {
            return Err(io::Error::last_os_error());
        }
        let path = self.0.join(name);
        if read(&path)?.as_deref() != old {
            return Err(io::Error::other(
                "Fichier modifié ou manquant. Original préservé.",
            ));
        }
        if old == Some(new) {
            return Ok(());
        }
        if let Some(previous) = old {
            replace(&path.with_extension("ciel.bak"), |f| {
                f.write_all(previous.as_bytes())
            })?;
        }
        replace(&path, |f| f.write_all(new.as_bytes()))?;
        #[cfg(unix)]
        dir.sync_all()?;
        Ok(())
    }

    pub fn profiles(&self, game: &Game) -> io::Result<(Vec<Profile>, usize)> {
        let mut profiles = Vec::new();
        let mut errors = 0;
        let entries = match fs::read_dir(&self.0) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok((profiles, errors)),
            result => result?,
        };
        for entry in entries {
            let entry = entry?;
            let file = entry.file_name();
            let name = file.to_string_lossy();
            if !name.starts_with("profil-") || !name.ends_with(".ciel") {
                continue;
            }
            let result =
                read(&entry.path()).and_then(|s| Profile::decode(&s.ok_or_else(invalid)?, game));
            match result {
                Ok(profile) if filename(profile.id) == name => profiles.push(profile),
                _ => {
                    errors += 1;
                    eprintln!("Profil illisible, conservé : {:?}", entry.path());
                }
            }
        }
        profiles.sort_by_cached_key(|p| p.name.to_lowercase());
        Ok((profiles, errors))
    }

    pub fn create(&self, name: String) -> io::Result<Profile> {
        if !valid_name(&name) {
            return Err(invalid());
        }
        let p = Profile {
            legacy_interior: false,
            id: random_id()?,
            name,
            pos: START,
            face: Face::Down,
            stay: Stay::default(),
        };
        self.commit(&filename(p.id), None, &p.encode())?;
        Ok(p)
    }

    pub fn save(&self, p: &Profile, game: &Game) -> io::Result<Profile> {
        if !game.stay.valid() || !game.can_stand(game.pos) {
            return Err(invalid());
        }
        let updated = Profile {
            legacy_interior: false,
            pos: game.pos,
            face: game.face,
            stay: game.stay,
            ..p.clone()
        };
        self.commit(&filename(p.id), Some(&p.encode()), &updated.encode())?;
        Ok(updated)
    }

    pub fn verify(&self, p: &Profile) -> io::Result<()> {
        if read(&self.0.join(filename(p.id)))?.as_deref() != Some(&p.encode()) {
            return Err(invalid());
        }
        Ok(())
    }

    pub fn reduce_motion(&self) -> io::Result<Option<bool>> {
        match read(&self.0.join(SETTINGS))?.as_deref() {
            None => Ok(None),
            Some(NORMAL_MOTION) => Ok(Some(false)),
            Some(REDUCED_MOTION) => Ok(Some(true)),
            _ => Err(invalid()),
        }
    }

    pub fn set_reduce_motion(&self, value: bool) -> io::Result<()> {
        let encode = |reduced| {
            if reduced {
                REDUCED_MOTION
            } else {
                NORMAL_MOTION
            }
        };
        let old = self.reduce_motion()?.map(encode);
        self.commit(SETTINGS, old, encode(value))
    }

    fn flag(&self, file: &str, prefix: &str) -> io::Result<Option<bool>> {
        read(&self.0.join(file))?
            .map(|text| match text.strip_prefix(prefix) {
                Some("true\n") => Ok(true),
                Some("false\n") => Ok(false),
                _ => Err(invalid()),
            })
            .transpose()
    }
    fn set_flag(&self, file: &str, prefix: &str, value: bool) -> io::Result<()> {
        let encode = |v: bool| format!("{prefix}{v}\n");
        let old = self.flag(file, prefix)?.map(encode);
        self.commit(file, old.as_deref(), &encode(value))
    }
    const DISPLAY: &'static str = "CIEL DISPLAY 1\nfullscreen=";
    const PERFORMANCE: &'static str = "CIEL PERFORMANCE 1\nenabled=";
    pub fn fullscreen(&self) -> io::Result<Option<bool>> {
        self.flag("display.ciel", Self::DISPLAY)
    }
    pub fn set_fullscreen(&self, value: bool) -> io::Result<()> {
        self.set_flag("display.ciel", Self::DISPLAY, value)
    }
    pub fn performance(&self) -> io::Result<Option<bool>> {
        self.flag("performance.ciel", Self::PERFORMANCE)
    }
    pub fn set_performance(&self, value: bool) -> io::Result<()> {
        self.set_flag("performance.ciel", Self::PERFORMANCE, value)
    }

    pub fn audio(&self) -> io::Result<Option<bool>> {
        self.flag("audio.ciel", "CIEL AUDIO 1\nenabled=")
    }
    pub fn set_audio(&self, v: bool) -> io::Result<()> {
        self.set_flag("audio.ciel", "CIEL AUDIO 1\nenabled=", v)
    }
    pub fn snapshot(&self, p: &Profile) -> io::Result<()> {
        self.verify(p)?;
        let name = format!("copie-{:016x}-{:016x}.txt", p.id, random_id()?);
        let journal =
            read(&self.0.join(format!("journal-{:016x}.ciel", p.id)))?.unwrap_or_default();
        self.commit(&name, None, &format!("{}{}", p.encode(), journal))
    }
    pub fn session(&self) -> io::Result<Option<u64>> {
        let Some(text) = read(&self.0.join(SESSION))? else {
            return Ok(None);
        };
        let hex = text
            .strip_prefix("CIEL SESSION 1\nactive=")
            .and_then(|s| s.strip_suffix('\n'))
            .ok_or_else(invalid)?;
        let id = u64::from_str_radix(hex, 16).map_err(|_| invalid())?;
        if format!("{id:016x}") != hex {
            return Err(invalid());
        }
        Ok(Some(id))
    }

    pub fn select(&self, id: u64) -> io::Result<()> {
        let session = |id| format!("CIEL SESSION 1\nactive={id:016x}\n");
        let old = self.session()?.map(session);
        self.commit(SESSION, old.as_deref(), &session(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::Scratch;

    #[test]
    fn legacy_windows_rooms_keep_their_coordinates_and_original_bytes() {
        for (room, x, y) in [
            ("school_reception", 800, 900),
            ("room_01", 150, 408),
            ("building_02", 3200, 4000),
            ("ctf_lobby", 900, 1100),
        ] {
            let dir = Scratch::new();
            let store = Store(dir.0.clone());
            let path = dir.0.join(filename(1));
            let original=format!("CIEL PROFILE 2\nroom={room}\nid=0000000000000001\nname=Zoé\nx={x}\ny={y}\nface=up\n");
            fs::write(&path, &original).unwrap();
            let mut game = Game::new();
            let (mut profiles, damaged) = store.profiles(&game).unwrap();
            assert_eq!(damaged, 0);
            let p = profiles.pop().unwrap();
            store.verify(&p).unwrap();
            assert_eq!(p.stay.zone.map().id, room);
            assert_eq!(p.pos, V(x as f32, y as f32));
            assert_eq!(fs::read_to_string(&path).unwrap(), original);
            game.resume(p.stay, p.pos, Face::Down);
            let saved = store.save(&p, &game).unwrap();
            assert!(!saved.legacy_interior);
            assert_eq!(
                fs::read_to_string(path.with_extension("ciel.bak")).unwrap(),
                original
            );
            assert_eq!(store.profiles(&game).unwrap().0, vec![saved]);
        }
    }

    #[test]
    fn interrupted_write_never_truncates_the_live_file() {
        let dir = Scratch::new();
        let file = dir.0.join(SESSION);
        fs::write(&file, "previous").unwrap();
        let error = replace(&file, |out| {
            out.write_all(b"half")?;
            Err(io::Error::other("disk full"))
        })
        .unwrap_err();
        assert_eq!(error.to_string(), "disk full");
        assert_eq!(fs::read_to_string(file).unwrap(), "previous");
        assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);
    }

    #[test]
    fn profile_parser_rejects_truncation_new_versions_and_impossible_states() {
        let game = Game::new();
        let good = Profile {
            legacy_interior: false,
            id: 1,
            name: "Anaïs".into(),
            pos: START,
            face: Face::Left,
            stay: Stay::default(),
        }
        .encode();
        for bad in [
            good.trim_end().to_owned(),
            good.replace("PROFILE 1", "PROFILE 2"),
            good.replace("Anaïs", " ../x"),
            good.replace("left", "up\nextra=1"),
            good.replace("1780", "1600"),
            good.replace("2610", "NaN"),
            good.replace("2610", "-1"),
            good.replace("left", "sideways"),
        ] {
            assert!(Profile::decode(&bad, &game).is_err(), "{bad}");
        }
    }

    #[test]
    fn stale_instance_cannot_overwrite_a_newer_save_or_its_backup() {
        let dir = Scratch::new();
        let store = Store(dir.0.clone());
        let original = store.create("Lou".into()).unwrap();
        let mut game = Game::new();
        game.pos.0 += 38.;
        let saved = store.save(&original, &game).unwrap();
        game.pos.0 += 70.;
        assert!(store.save(&original, &game).is_err());
        let path = dir.0.join(filename(original.id));
        assert_eq!(read(&path).unwrap().unwrap(), saved.encode());
        assert_eq!(
            read(&path.with_extension("ciel.bak")).unwrap().unwrap(),
            original.encode()
        );
    }
}
