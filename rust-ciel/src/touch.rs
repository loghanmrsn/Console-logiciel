//! All positions are in the same 800 × 480 logical viewport as SDL drawing.
use crate::{
    activities::{Activity, Task},
    app::{Action, App, Page, Panel},
    bench::{Gesture, Part},
    platform::Rect,
    rooms::{Interaction, Zone},
    storage::{read, Store},
    world::V,
};
use std::io;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Id(pub i64, pub i64);
pub const MOUSE: Id = Id(-1, 0);
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Down,
    Move,
    Up,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    pub enabled: bool,
    pub visible: bool,
    pub size: usize,
    pub opacity: usize,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            enabled: false,
            visible: true,
            size: 1,
            opacity: 1,
        }
    }
}
impl Options {
    fn encode(self) -> String {
        format!(
            "CIEL TOUCH 1\nenabled={}\nvisible={}\nsize={}\nopacity={}\n",
            self.enabled, self.visible, self.size, self.opacity
        )
    }
    const FILE: &'static str = "tactile.ciel";
    pub fn load(store: &Store) -> io::Result<Option<Self>> {
        let Some(data) = read(&store.0.join(Self::FILE))? else {
            return Ok(None);
        };
        let bad = || io::Error::from(io::ErrorKind::InvalidData);
        let mut lines = data.lines();
        if lines.next() != Some("CIEL TOUCH 1") {
            return Err(bad());
        }
        let mut field = |key: &str| {
            lines
                .next()
                .and_then(|s| s.strip_prefix(key))
                .ok_or_else(bad)
        };
        let settings = Self {
            enabled: field("enabled=")?.parse().map_err(|_| bad())?,
            visible: field("visible=")?.parse().map_err(|_| bad())?,
            size: field("size=")?.parse().map_err(|_| bad())?,
            opacity: field("opacity=")?.parse().map_err(|_| bad())?,
        };
        if settings.size > 2 || settings.opacity > 2 || settings.encode() != data {
            return Err(bad());
        }
        Ok(Some(settings))
    }
    pub fn radius(self) -> i32 {
        [50, 60, 70][self.size]
    }
    pub fn alpha(self) -> u8 {
        [89, 140, 191][self.opacity]
    }
    pub fn keys(self) -> [(V, &'static str); 4] {
        let offset = [45., 52., 59.][self.size];
        [
            (V(694. + offset, 350.), "A"),
            (V(694., 350. + offset), "B"),
            (V(694., 350. - offset), "X"),
            (V(694. - offset, 350.), "Y"),
        ]
    }
    pub fn key_radius(self) -> i32 {
        [23, 27, 30][self.size]
    }
}
// Building A has a low exit on the left. Keep the thumb clear of the door.
pub fn base(zone: Zone) -> V {
    V(100., if zone == Zone::A { 265. } else { 359. })
}
#[derive(Default)]
pub struct State {
    pub options: Options,
    pub cursor: usize,
    pub stick: Option<(Id, V, V)>,
    pub keys: [Option<Id>; 4],
    carry: Option<Carry>,
    erase: Option<(Id, u8)>,
    legacy: Option<Id>,
}
struct Carry {
    id: Id,
    start: V,
    now: V,
    target: DropZone,
}
impl State {
    pub fn new(store: &Store, message: &mut Option<&'static str>) -> Self {
        let options = Options::load(store)
            .unwrap_or_else(|_| {
                message.get_or_insert("Réglages tactiles illisibles. Fichier conservé.");
                None
            })
            .unwrap_or_default();
        Self {
            options,
            ..Self::default()
        }
    }
    pub fn cancel(&mut self) {
        self.stick = None;
        self.keys = [None; 4];
        self.carry = None;
        self.erase = None;
        self.legacy = None;
    }
    pub fn direction(&self) -> V {
        self.stick.map_or(V::default(), |(_, _, d)| d)
    }
    pub fn drag_label(&self) -> &'static str {
        match self.carry.as_ref().map(|c| &c.target) {
            Some(DropZone::Mat) => "Vers le tapis",
            Some(DropZone::Slot) => "Vers le logement",
            _ => "Déposer",
        }
    }
    pub fn carrying(&self) -> bool {
        self.carry.is_some()
    }
    pub fn carried(&self) -> Option<V> {
        self.carry
            .as_ref()
            .filter(|c| (c.now - c.start).squared() > 100.)
            .map(|c| c.now)
    }
    pub fn adjust(&mut self, store: &Store, i: usize) -> io::Result<()> {
        let mut next = self.options;
        match i {
            0 => next.enabled = !next.enabled,
            1 => next.visible = !next.visible,
            2 => next.size = (next.size + 1) % 3,
            3 => next.opacity = (next.opacity + 1) % 3,
            _ => return Ok(()),
        }
        let old = Options::load(store)?;
        if old.unwrap_or_default() != self.options {
            return Err(io::Error::from(io::ErrorKind::WouldBlock));
        }
        store.commit(
            Options::FILE,
            old.map(Options::encode).as_deref(),
            &next.encode(),
        )?;
        self.options = next;
        self.cancel();
        Ok(())
    }
    fn motion(&mut self, id: Id, point: V) {
        if let Some((owner, origin, d)) = &mut self.stick {
            if id == *owner {
                let delta = point - *origin;
                let len = delta.length();
                *d = if len < 9. {
                    V::default()
                } else {
                    delta * (1. / len.max(40.))
                };
            }
        }
        if let Some(c) = self.carry.as_mut().filter(|c| c.id == id) {
            c.now = point
        }
        if self.erase.is_some_and(|(owner, _)| owner == id) && !erase_area(point) {
            self.erase = None
        }
    }
    pub fn repeat(&mut self) -> bool {
        if let Some((_, ticks)) = &mut self.erase {
            *ticks -= 1;
            if *ticks == 0 {
                *ticks = 6;
                return true;
            }
        }
        false
    }
}
fn hit(p: V, r: Rect) -> bool {
    r.overlaps(Rect::new(p.0 as i32, p.1 as i32, 1, 1))
}
fn erase_area(p: V) -> bool {
    hit(p, crate::editor::COMMANDS[4].1) || hit(p, crate::menu::ERASE)
}
// A drag may finish only on a compatible target. Never interpret a drop as
// Quit, Reset or Validate. Normal tap-then-tap remains available.
enum DropZone {
    Mat,
    Slot,
    Buttons(usize, usize),
}
impl DropZone {
    fn grab(a: &Activity, p: V) -> Option<Self> {
        use Task::*;
        if a.won || a.locked {
            return None;
        }
        if let Some(b) = &a.bench {
            if b.hand != Part::Empty {
                return None;
            }
            return match b.controls().iter().find(|g| hit(p, g.hit()))? {
                Gesture::Slot(_) | Gesture::Drive => Some(Self::Mat),
                Gesture::Pick(_) => Some(Self::Slot),
                _ => None,
            };
        }
        let (sources, start, end) = match a.task {
            Port => (1, 1, 5),
            Link => (2, 2, 6),
            Wires => (3, 3, 6),
            Repair => (1, 1, 4),
            Backup => (2, 2, 3),
            Ip4 | Ip6 | Routing if a.path.is_some() => (2, 2, 4),
            Disk | Video => (0, 0, 0),
            _ => return None,
        };
        let i = a.buttons().iter().position(|b| hit(p, b.rect))?;
        match a.task {
            Disk if i == 4 && a.spare_available() => Some(Self::Buttons(2, 3)),
            Video if i < 4 && [a.display.output, a.display.input][i / 2] == Some(i % 2) => {
                Some(Self::Buttons(i ^ 1, (i ^ 1) + 1))
            }
            _ if i < sources => Some(Self::Buttons(start, end)),
            _ => None,
        }
    }
    fn accepts(&self, a: &Activity, p: V) -> bool {
        if a.won || a.error {
            return false;
        }
        match *self {
            Self::Mat => a
                .bench
                .as_ref()
                .is_some_and(|b| b.hand == Part::Old && hit(p, Gesture::Mat.hit())),
            Self::Slot => a.bench.as_ref().is_some_and(|b| {
                b.hand == Part::New
                    && b.controls()
                        .iter()
                        .any(|g| matches!(g, Gesture::Slot(_) | Gesture::Drive) && hit(p, g.hit()))
            }),
            Self::Buttons(from, to) => a
                .buttons()
                .iter()
                .enumerate()
                .any(|(i, b)| (from..to).contains(&i) && hit(p, b.rect)),
        }
    }
}

impl App {
    pub fn exploring(&self) -> bool {
        self.page == Page::Play
            && self.panel == Panel::None
            && self.activity.is_none()
            && self.escort == 0
            && !self.save_failed
    }
    pub fn virtual_pad(&self) -> bool {
        self.exploring() && self.touch.options.enabled && self.touch.options.visible
    }
    // Project the same nearby spot as the interaction banner. Range, walls
    // and the selected case still go through Game::nearby and App::action.
    fn at_spot(&self, p: V) -> bool {
        let g = &self.game;
        let Some(spot) = g.nearby() else { return false };
        let camera = g.camera(772, 390);
        let project = |v: V| V(400., 249.) + (v - camera) * g.stay.zone.map().zoom;
        let V(x, y) = p - project(spot.at);
        if matches!(spot.interaction, Interaction::Travel(..)) {
            return x.abs() <= 65. && (-106. ..=44.).contains(&y);
        }
        let actor = match spot.interaction {
            Interaction::Start(Task::Ram) => Some(V(214., 447.)),
            Interaction::Start(Task::Heading) => Some(V(400., 472.)),
            Interaction::Start(Task::Guide) => Some(spot.at),
            _ => None,
        };
        if let Some(a) = actor {
            let V(dx, dy) = p - project(a);
            if dx.abs() < 36. && (-63. ..=18.).contains(&dy) {
                return true;
            }
        }
        x.abs() <= 82.
            && (if matches!(g.stay.zone, Zone::School | Zone::Web) {
                -140.
            } else {
                -88.
            }..=33.)
                .contains(&y)
    }
    pub(crate) fn pointer(&mut self, id: Id, phase: Phase, x: i32, y: i32) {
        use Action::*;
        let opt = self.touch.options;
        if !opt.enabled {
            if id == MOUSE {
                if phase == Phase::Down {
                    self.action(Click(x, y))
                }
                return;
            }
            match phase {
                Phase::Down if self.touch.legacy.is_none() => {
                    self.touch.legacy = Some(id);
                    self.action(Touch(x, y))
                }
                Phase::Move if self.touch.legacy == Some(id) => self.action(Drag(x, y)),
                Phase::Up if self.touch.legacy == Some(id) => {
                    self.touch.legacy = None;
                    self.action(Release)
                }
                _ => (),
            }
            return;
        }
        let point = V(x as f32, y as f32);
        if phase == Phase::Move {
            self.touch.motion(id, point);
            return;
        }
        if phase == Phase::Up {
            if self.touch.stick.is_some_and(|s| s.0 == id) {
                self.touch.stick = None
            }
            for held in &mut self.touch.keys {
                if *held == Some(id) {
                    *held = None
                }
            }
            if self.touch.erase.is_some_and(|e| e.0 == id) {
                self.touch.erase = None
            }
            if self.touch.carry.as_ref().is_some_and(|c| c.id == id) {
                let c = self.touch.carry.take().unwrap();
                if (point - c.start).squared() > 100.
                    && self
                        .activity
                        .as_ref()
                        .is_some_and(|a| c.target.accepts(a, point))
                {
                    self.action(Click(x, y))
                }
            }
            return;
        }
        if self.virtual_pad() {
            for (i, (pos, _)) in opt.keys().iter().enumerate() {
                if (point - *pos).length() <= opt.key_radius() as f32 + 3. {
                    if self.touch.keys[i].is_none() {
                        self.touch.keys[i] = Some(id);
                        match i {
                            0 => self.action(Space),
                            1 => self.action(PauseKey),
                            3 if self.game.stay.zone == Zone::Place => self.action(Select),
                            3 => self.panel = Panel::Guide,
                            _ => (),
                        }
                    }
                    return;
                }
            }
            let base = base(self.game.stay.zone);
            if (point - base).length() <= opt.radius() as f32 + 9. {
                if self.touch.stick.is_none() {
                    self.touch.stick = Some((id, base, V::default()));
                    self.touch.motion(id, point)
                }
                return;
            }
        }
        if self.touch.carry.is_some() {
            return;
        }
        if self.exploring()
            && hit(point, Rect::new(14, 54, 772, 390))
            && !crate::menu::hud_hit(self, x, y)
        {
            if self.at_spot(point) {
                self.action(Space);
                return;
            }
            if self.touch.stick.is_none() {
                self.touch.stick = Some((id, point, V::default()))
            }
            return;
        }
        if let Some(target) = self
            .activity
            .as_ref()
            .and_then(|a| DropZone::grab(a, point))
        {
            self.touch.carry = Some(Carry {
                id,
                start: point,
                now: point,
                target,
            });
        }
        if (matches!(self.panel, Panel::Create { .. }) && hit(point, crate::menu::ERASE))
            || (self
                .activity
                .as_ref()
                .is_some_and(|a| a.editor.is_some() && !a.won)
                && hit(point, crate::editor::COMMANDS[4].1))
        {
            self.touch.erase = Some((id, 30))
        }
        self.action(Click(x, y))
    }
}
