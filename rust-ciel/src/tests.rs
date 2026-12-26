//! Exercise the same actions and real files as the SDL frontend, without touching
//! XDG_DATA_HOME or changing a process-global variable in parallel tests.
use crate::app::{
    Action::{self, *},
    App, Page, Panel,
};
use crate::storage::Store;
use crate::world::{Face, START, V};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Scratch(pub PathBuf);
impl Scratch {
    pub fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "ciel-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn launch(&self) -> App {
        App::new(Store(self.0.join("saves")), false)
    }
    fn profile(&self, app: &App) -> PathBuf {
        self.0.join(format!(
            "saves/profil-{:016x}.ciel",
            app.profile().unwrap().id
        ))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn press(app: &mut App, keys: &[Action]) {
    for &key in keys {
        app.action(key);
    }
}

fn type_name(app: &mut App, name: &str) {
    assert!(matches!(app.panel, Panel::Create { .. }));
    for c in name.chars() {
        app.action(Text(c));
    }
    app.action(Confirm);
}

fn walk(app: &mut App, dir: V) {
    for _ in 0..60 {
        app.tick(dir, true, true);
    }
}

fn first_player(dir: &Scratch) -> App {
    let mut app = dir.launch();
    app.action(Confirm);
    type_name(&mut app, "Zoé");
    assert_eq!(app.page, Page::Play);
    app
}

#[test]
fn cold_start_pause_resume_exit() {
    let dir = Scratch::new();
    let mut app = dir.launch();
    app.action(PauseKey);
    assert_eq!(app.page, Page::Menu);
    walk(&mut app, V(1., 0.));
    assert_eq!(app.game.pos, START);
    app.action(Confirm);
    type_name(&mut app, "Chat");
    walk(&mut app, V(0., -1.));
    app.action(Back);
    let at = app.game.pos;
    assert_eq!(at, V(2610., 1705.));
    let water = app.game.water;
    walk(&mut app, V(1., 0.));
    assert_eq!(at, app.game.pos);
    assert_eq!(water, app.game.water);
    app.action(PauseKey);
    assert_eq!(app.page, Page::Play);
    press(&mut app, &[Back, Previous, Confirm]);
    assert_eq!(app.page, Page::Quit);
    assert_eq!(dir.launch().game.pos, at);
}

#[test]
fn two_profiles_change_order_and_resume_independently_across_restarts() {
    let dir = Scratch::new();
    let mut app = first_player(&dir);
    walk(&mut app, V(0., -1.));
    press(&mut app, &[Back, Next, Confirm, Next, Confirm]);
    let first = app.profile().unwrap().clone();
    let path = dir.profile(&app);
    let saved = fs::read(&path).unwrap();
    type_name(&mut app, "Alice B");
    assert_eq!(app.game.pos, START);
    assert_eq!(app.game.face, Face::Down);
    assert_eq!(app.game.water, 0.);
    assert_ne!(dir.profile(&app), path);
    app.action(Confirm);
    walk(&mut app, V(-1., 0.));
    app.action(Close);
    let second = app.profile().unwrap().clone();
    assert_eq!(second.face, Face::Left);
    assert_ne!(first.pos, second.pos);
    assert_eq!(fs::read(&path).unwrap(), saved);
    drop(app);
    let mut again = dir.launch();
    assert_eq!(again.profile(), Some(&second));
    assert_eq!(again.game.pos, second.pos);
    assert_eq!(again.game.face, second.face);
    press(&mut again, &[Next, Confirm, Next, Confirm]);
    assert_eq!(again.profile(), Some(&first));
    assert_eq!(again.game.pos, first.pos);
    assert_eq!(again.game.face, first.face);
    again.action(Back);
    let final_session = dir.launch();
    assert_eq!(final_session.profile(), Some(&first));
    assert_eq!(final_session.profiles, [second, first]);
}

#[test]
fn invalid_or_missing_active_file_never_replaces_another_profile() {
    let dir = Scratch::new();
    let mut app = first_player(&dir);
    press(&mut app, &[Back, Next, Confirm, Next, Confirm]);
    type_name(&mut app, "Mia");
    let file = dir.profile(&app);
    fs::remove_file(&file).unwrap();
    let missing = dir.launch();
    assert!(missing.profile().is_none() && missing.message.is_some());
    assert!(!file.exists());
    fs::write(&file, [0xff, 0x0]).unwrap();
    let mut broken = dir.launch();
    assert!(broken.profile().is_none());
    assert_eq!(broken.damaged, 1);
    assert_eq!(broken.profiles.len(), 1);
    press(&mut broken, &[Confirm, Confirm, Confirm]);
    assert_eq!(broken.profile().unwrap().name, "Zoé");
    assert_eq!(broken.page, Page::Play);
    walk(&mut broken, V(1., 0.));
    broken.action(Close);
    assert_eq!(fs::read(&file).unwrap(), [0xff, 0x0]);
}

#[test]
fn corrupted_session_is_preserved_and_selection_is_explicit() {
    let dir = Scratch::new();
    first_player(&dir);
    let file = dir.0.join("saves/session.ciel");
    fs::remove_file(&file).unwrap();
    let mut app = dir.launch();
    assert!(app.profile().is_none());
    assert!(app.message.is_none());
    press(&mut app, &[Confirm, Confirm]);
    assert_eq!(dir.launch().profile(), app.profile());
    fs::write(&file, "CIEL SESSION 5\n").unwrap();
    let mut app = dir.launch();
    assert!(app.profile().is_none() && app.message.is_some());
    press(&mut app, &[Confirm, Confirm]);
    assert!(app.profile().is_some() && app.message.is_some());
    assert_eq!(fs::read_to_string(file).unwrap(), "CIEL SESSION 5\n");
}

#[test]
fn corrupted_during_play_blocks_switch_and_quit_until_explicit_discard_or_retry() {
    let dir = Scratch::new();
    let mut app = first_player(&dir);
    let file = dir.profile(&app);
    let valid = fs::read(&file).unwrap();
    fs::write(&file, "broken").unwrap();
    walk(&mut app, V(1., 0.));
    press(&mut app, &[Back, Next, Confirm, Close]);
    assert!(app.save_failed);
    assert_eq!(app.page, Page::Pause);
    assert_eq!(app.panel, Panel::None);
    assert_eq!(fs::read_to_string(&file).unwrap(), "broken");
    fs::write(&file, valid).unwrap();
    app.action(Confirm);
    assert!(!app.save_failed);
    assert_eq!(dir.launch().game.pos, app.game.pos);
    fs::write(&file, "broken again").unwrap();
    press(&mut app, &[Back, Discard]);
    assert_eq!(app.page, Page::Play);
    walk(&mut app, V(-1., 0.));
    press(&mut app, &[Close, Discard]);
    assert_eq!(app.page, Page::Quit);
    assert_eq!(fs::read_to_string(file).unwrap(), "broken again");
}

#[test]
fn input_uses_unicode_characters_validates_and_allows_cancellation() {
    let dir = Scratch::new();
    let mut app = dir.launch();
    press(&mut app, &[Next, Confirm, Confirm]);
    app.action(Text('/'));
    assert!(app.message.is_some());
    assert!(app.input.is_empty());
    for name in ["", "  ", "Ad.mïn42"] {
        type_name(&mut app, name);
        assert!(app.message.is_some());
        assert!(app.profile().is_none());
        press(&mut app, &[Back, Confirm]);
    }
    for _ in 0..17 {
        app.action(Text('é'));
    }
    assert_eq!(app.input.chars().count(), 16);
    press(&mut app, &[Erase, Text('x'), Confirm]);
    assert_eq!(app.profile().unwrap().name, format!("{}x", "é".repeat(15)));
    press(&mut app, &[Next, Confirm, Next, Confirm]);
    type_name(&mut app, &format!("{}X", "É".repeat(15)));
    assert!(app.message.is_some());
    assert_eq!(app.profiles.len(), 1);
}

#[test]
fn shared_motion_preference_survives_restart_and_keeps_walking_animated() {
    let dir = Scratch::new();
    let mut app = first_player(&dir);
    for _ in 0..90 {
        app.tick(V::default(), false, true);
    }
    assert_eq!(app.game.frame(), 4);
    assert!(app.game.water > 0.);
    press(&mut app, &[Back, Next, Next, Confirm]);
    assert_eq!(app.panel, Panel::Settings);
    press(&mut app, &[Confirm, Back]);
    assert_eq!(app.page, Page::Pause);
    assert!(app.game.reduce_motion);
    press(&mut app, &[Previous, Confirm, Next, Confirm]);
    type_name(&mut app, "Nico");
    assert!(app.game.reduce_motion);
    app.action(Close);
    let mut app = dir.launch();
    assert!(app.game.reduce_motion);
    app.action(Confirm);
    for _ in 0..90 {
        app.tick(V::default(), false, true);
    }
    assert_eq!(app.game.water, 0.);
    assert_eq!(app.game.frame(), 0);
    for _ in 0..12 {
        app.tick(V(1., 0.), false, true);
    }
    assert_ne!(app.game.frame(), 0);
    assert!(app.game.pos.0 > START.0);
    press(
        &mut app,
        &[Back, Next, Next, Confirm, Previous, Back, PauseKey],
    );
    assert_eq!(app.page, Page::Play);
    app.tick(V::default(), false, true);
    assert!(app.game.water > 0.);
    assert!(!dir.launch().game.reduce_motion);
}

#[test]
fn invalid_preferences_are_not_overwritten() {
    let dir = Scratch::new();
    first_player(&dir);
    let path = dir.0.join("saves/settings.ciel");
    fs::write(&path, "CIEL SETTINGS 2\nreduce_motion=true\n").unwrap();
    let mut app = dir.launch();
    assert!(app.message.is_some());
    press(&mut app, &[Next, Next, Confirm, Next]);
    assert!(app.message.is_some());
    assert!(!app.game.reduce_motion);
    assert_eq!(
        fs::read_to_string(path).unwrap(),
        "CIEL SETTINGS 2\nreduce_motion=true\n"
    );
    assert_eq!(app.profile().unwrap().name, "Zoé");
}

#[test]
fn legacy_profile_on_facade_loads_and_can_move_away() {
    let dir = Scratch::new();
    let app = first_player(&dir);
    let path = dir.profile(&app);
    let old = format!(
        "CIEL PROFILE 1\nid={:016x}\nname=Zoé\nx=2360\ny=530\nface=up\n",
        app.profile().unwrap().id
    );
    fs::write(&path, &old).unwrap();
    let mut app = dir.launch();
    assert_eq!(app.damaged, 0);
    assert_eq!(app.game.pos, V(2360., 530.));
    assert_eq!(fs::read_to_string(path).unwrap(), old);
    app.action(Confirm);
    walk(&mut app, V(0., 1.));
    assert!(app.game.pos.1 > 600.);
}

#[test]
fn display_shortcut_and_settings_only_persist_successful_changes() {
    let dir = Scratch::new();
    let mut app = dir.launch();
    app.action(Fullscreen);
    app.apply_display(|yes| {
        assert!(yes);
        Ok(())
    });
    let mut app = dir.launch();
    assert!(app.fullscreen);
    press(&mut app, &[Click(541, 401), Vertical(true), Confirm]);
    app.apply_display(|yes| {
        assert!(!yes);
        Err("échec SDL".into())
    });
    assert!(dir.launch().fullscreen);
    app.action(Click(441, 285));
    app.apply_display(|_| Ok(()));
    assert!(!dir.launch().fullscreen);
}

#[test]
fn fountain_foreground_and_sprint_contacts() {
    let mut game = crate::world::Game::new();
    let fountain = game.bodies.iter().find(|b| b.image == "water").unwrap();
    assert!(fountain.sort_y() <= 1600.);
    assert!(fountain.sort_y() > 1495.);
    for sign in [-1., 1.] {
        game.restore(V(2610., 1705.), Face::Up);
        for _ in 0..45 {
            game.tick(V(sign, -1.), true, true);
            assert!(game.can_stand(game.pos));
        }
        assert!((game.pos.0 - 2610.).abs() > 105.);
    }
}

#[test]
fn launcher_keyboard_and_mouse_keep_profiles_separate() {
    let dir = Scratch::new();
    let mut app = dir.launch();
    assert_eq!(app.page, Page::Menu);
    press(&mut app, &[Previous, Confirm, Next, Confirm, Confirm]);
    type_name(&mut app, "Alice");
    app.action(Confirm);
    assert_eq!(app.page, Page::Play);
    walk(&mut app, V(0., -1.));
    let alice = app.game.pos;
    press(&mut app, &[PauseKey, Next, Next, Next, Confirm]);
    assert_eq!(app.page, Page::Menu);
    assert_eq!(app.profile().unwrap().pos, alice);
    // In the launcher, movement must not advance the game.
    walk(&mut app, V(1., 0.));
    assert_eq!(app.game.pos, alice);
    press(&mut app, &[Click(400, 405), Click(400, 311)]);
    type_name(&mut app, "Bob");
    app.action(Click(242, 405));
    assert_eq!(app.page, Page::Play);
    assert_eq!(app.game.pos, START);
    walk(&mut app, V(1., 0.));
    let bob = app.game.pos;
    press(&mut app, &[Click(710, 86), Click(550, 408), Close]);
    assert_eq!(app.page, Page::Quit);
    let mut again = dir.launch();
    assert_eq!(again.page, Page::Menu);
    assert_eq!(again.profile().unwrap().name, "Bob");
    assert_eq!(again.game.pos, bob);
    press(&mut again, &[Next, Confirm, Previous, Confirm, Confirm]);
    assert_eq!(again.profile().unwrap().name, "Alice");
    assert_eq!(again.game.pos, alice);
    assert_ne!(alice, bob);
}

#[test]
fn compact_screen_defaults_to_fullscreen_until_an_explicit_choice() {
    let dir = Scratch::new();
    let launch = || App::new(Store(dir.0.join("saves")), true);
    let mut app = launch();
    assert!(app.fullscreen);
    app.action(Fullscreen);
    app.apply_display(|mode| {
        assert!(!mode);
        Ok(())
    });
    assert!(!launch().fullscreen);
    let path = dir.0.join("saves/display.ciel");
    fs::write(&path, "future version").unwrap();
    let mut app = launch();
    assert!(app.message.is_some());
    app.action(Fullscreen);
    app.apply_display(|_| Ok(()));
    assert!(app.message.is_some());
    assert_eq!(fs::read_to_string(path).unwrap(), "future version");
}

#[test]
fn virtual_keyboard_cancel_create_and_restart() {
    let dir = Scratch::new();
    let mut app = dir.launch();
    let shift = Click(80, 442);
    let validate = Click(690, 442);
    let cancel = Click(720, 26);
    let zoe = [shift, Click(130, 231), Click(668, 231), Click(232, 386)];
    app.action(Click(237, 404));
    press(&mut app, &zoe);
    assert_eq!(app.input, "Zoé");
    press(&mut app, &[shift, cancel]);
    assert!(app.input.is_empty() && !app.shift && dir.launch().profiles.is_empty());
    assert_eq!(app.panel, Panel::None);
    press(&mut app, &[Click(400, 405), Click(400, 370)]);
    assert_eq!(app.panel, Panel::Create { launch: false });
    press(&mut app, &[Click(55, 230), cancel]);
    assert_eq!(app.panel, Panel::Profiles);
    assert!(dir.launch().profiles.is_empty());
    app.action(Click(400, 370));
    press(&mut app, &zoe);
    press(&mut app, &[validate, Close]);
    let again = dir.launch();
    assert_eq!(again.profiles.len(), 1);
    assert_eq!(again.profile().unwrap().name, "Zoé");
}

#[test]
fn azerty_rows_accents_and_controls_share_the_physical_limit() {
    let dir = Scratch::new();
    let mut app = dir.launch();
    app.action(Confirm);
    let maj = Click(75, 442);
    let delete = Click(515, 442);
    for (row, letters) in [
        "1234567890",
        "azertyuiop",
        "qsdfghjklm",
        "wxcvbn-_.'",
        "àâæçéèêëîïôœùûüÿ",
    ]
    .iter()
    .enumerate()
    {
        let n = letters.chars().count();
        for (i, c) in letters.chars().enumerate() {
            let key = Click(16 + ((2 * i + 1) * 384 / n) as i32, 179 + row as i32 * 52);
            app.action(key);
            assert_eq!(app.input, c.to_string());
            app.action(delete);
            if c.is_alphabetic() {
                press(&mut app, &[maj, key, key]);
                assert_eq!(app.input, format!("{}{c}", c.to_uppercase()));
                press(&mut app, &[delete, delete]);
            }
        }
    }
    press(
        &mut app,
        &[Text('P'), Text('i'), Click(250, 440), Click(281, 176)],
    );
    assert_eq!(app.input, "Pi 4");
    for _ in 0..13 {
        app.action(Click(232, 386));
    }
    assert_eq!(app.input, format!("Pi 4{}", "é".repeat(12)));
    assert!(app.message.is_some());
    press(&mut app, &[delete, Text('x'), Click(684, 442)]);
    assert_eq!(
        app.profile().unwrap().name,
        format!("Pi 4{}x", "é".repeat(11))
    );
}

fn travel(app: &mut App, dir: V, frames: usize) {
    for _ in 0..frames {
        app.tick(dir, true, false);
        assert!(app.game.can_stand(app.game.pos), "{:?}", app.game.pos);
    }
    app.tick(V::default(), false, false);
}

use crate::activities::{Task, Task::*};
use crate::rooms::{Interaction, Zone, Zone::*, ENTRANCES};

#[test]
fn ritz_is_now_free_to_visit_from_the_fountain() {
    let dir = Scratch::new();
    let mut app = first_player(&dir);
    let (up, left, down) = (V(0., -1.), V(-1., 0.), V(0., 1.));
    for (v, n) in [(left, 122), (up, 229), (left, 244), (up, 150)] {
        travel(&mut app, v, n);
    }
    app.action(Click(400, 90));
    assert_eq!(app.game.stay.zone, Hall);
    travel(&mut app, up, 140);
    app.action(Space);
    assert!(!app.game.stay.reserved && app.activity.is_none());
    travel(&mut app, down, 170);
    app.action(Space);
    travel(&mut app, down, 50);
    assert_eq!(app.game.stay.zone, Place);
    assert!(app.game.pos.1 > 600.);
}

#[test]
fn legacy_hotel_guest_can_leave_with_reservation_intact() {
    let dir = Scratch::new();
    let app = first_player(&dir);
    let file = dir.profile(&app);
    let record=format!("CIEL PROFILE 3\nid={:016x}\nname=Zoé\nx=700\ny=390\nface=up\nroom=hotel_it\nreserved=true\nclues=15\nrepaired=true\n",app.profile().unwrap().id);
    fs::write(&file, &record).unwrap();
    let mut app = dir.launch();
    assert_eq!(fs::read_to_string(&file).unwrap(), record);
    press(&mut app, &[Confirm, Space]);
    assert!(app.activity.is_none());
    travel(&mut app, V(0., 1.), 110);
    app.action(Space);
    assert_eq!(app.game.stay.zone, Hall);
    assert!(dir.launch().game.stay.repaired);
    let bad = record.replace("clues=15", "clues=16");
    fs::write(&file, &bad).unwrap();
    assert_eq!(dir.launch().damaged, 1);
    assert_eq!(fs::read_to_string(file).unwrap(), bad);
}

#[test]
fn all_facades_stop_sprint_and_every_return_is_walkable() {
    let dir = Scratch::new();
    let mut app = first_player(&dir);
    for e in ENTRANCES {
        let toward = if e.room == A { 1. } else { -1. };
        assert!(app.game.can_stand(e.landing), "{:?}", e.room);
        app.game.restore(e.landing, Face::Up);
        travel(&mut app, V(0., toward), 40);
        assert!(
            app.game.nearby().is_some(),
            "{:?} {:?}",
            e.room,
            app.game.pos
        );
        travel(&mut app, V(1., toward), 10);
        assert_eq!(app.game.nearby().unwrap().label, "Entrer");
        app.action(Click(400, 90));
        assert_eq!(app.game.stay.zone, e.room);
        travel(&mut app, V(0., 1.), 40);
        assert_eq!(app.game.nearby().unwrap().label, "Sortir");
        app.action(Space);
        assert_eq!(app.game.pos, e.landing);
        travel(&mut app, V(0., -toward), 10);
        assert_eq!(app.game.stay.zone, Place);
        assert!((app.game.pos - e.landing).length() > 10., "{:?}", e.room);
        assert!(!app.save_failed);
    }
}

fn tap(app: &mut App, i: usize) {
    let a = app.activity.as_ref().unwrap();
    let r = a.buttons()[i].rect;
    action_point(app, r.x + r.w / 2, r.y + r.h / 2);
}
// Coordinates in the logical SDL window, deliberately independent from the hit boxes.
pub const RAM_STEPS: &[(i32, i32)] = &[
    (55, 355),
    (250, 220),
    (225, 194),
    (472, 194),
    (350, 194),
    (660, 155),
    (225, 278),
    (472, 278),
    (350, 278),
    (660, 155),
    (660, 319),
    (650, 295),
    (350, 194), // reversed
    (380, 445),
    (350, 194),
    (225, 194),
    (640, 444), // missing right latch
    (472, 194),
    (650, 355),
    (350, 278),
    (225, 278),
    (472, 278),
    (640, 444),
    (640, 444),
    (55, 355),
    (478, 358),
];
pub const HTML_STEPS: &[(i32, i32)] = &[
    (505, 453),
    (40, 250),
    (702, 451), // mismatched close
    (296, 160),
    (505, 453),
    (40, 250),
    (702, 451),
];
fn action_point(a: &mut App, x: i32, y: i32) {
    if a.touch.options.enabled {
        press_screen(a, x, y)
    } else {
        a.action(Click(x, y))
    }
}
fn solve(app: &mut App, t: Task) {
    let steps: &[usize] = match t {
        Ram | Ssd | Heading | WebLink => {
            let taps: &[(i32, i32)] = match t {
                Ram => RAM_STEPS,
                Ssd => &[
                    (55, 355),
                    (250, 220),
                    (200, 356),
                    (660, 155),
                    (660, 319),
                    (650, 295),
                    (200, 356),
                    (640, 444), // missing screw
                    (379, 357),
                    (640, 444),
                    (640, 444),
                    (55, 355),
                    (478, 358),
                ],
                Heading => HTML_STEPS,
                _ => &[(100, 352), (702, 451)],
            };
            for &(x, y) in taps {
                action_point(app, x, y);
            }
            &[]
        }
        Repair => &[0, 1, 4, 5],
        Video => &[0, 1, 4, 5],
        Disk => &[2, 4, 4, 2, 4],
        Backup => &[0, 2, 3],
        Port => &[0, 1, 5],
        Link => &[0, 2, 1, 3, 6],
        Wires => &[0, 5, 1, 4, 2, 3, 6],
        Ip4 => &[0, 0, 1, 2, 2, 2, 3, 0, 3, 4],
        Ip6 => &[0, 0, 0, 1, 2, 2, 3, 0, 3, 4],
        Routing => &[0, 0, 1, 1, 1, 2, 3, 1, 2, 4],
        _ => panic!(),
    };
    for &i in steps {
        tap(app, i);
    }
    assert!(app.activity.as_ref().unwrap().won, "{t:?}");
    assert!(!app.save_failed);
}
fn station(app: &mut App, z: Zone, t: Task) {
    let spot = z
        .spots()
        .iter()
        .find(|p| p.interaction == Interaction::Start(t))
        .unwrap();
    app.game.go(z, spot.at, Face::Up);
    app.action(Space);
    assert_eq!(app.activity.as_ref().unwrap().task, t);
}

#[test]
fn all_six_simulations_retry_replay_and_two_profiles_on_disk() {
    let dir = Scratch::new();
    let mut app = first_player(&dir);
    for (z, t) in [
        (Hardware, Ram),
        (Hardware, Ssd),
        (Storage, Disk),
        (Storage, Backup),
        (Ethernet, Port),
        (Ethernet, Link),
    ] {
        station(&mut app, z, t);
        if matches!(t, Ram | Ssd) {
            app.action(Click(250, 220));
        } else {
            let run = app.activity.as_ref().unwrap().buttons().len() - 2;
            tap(&mut app, run);
        }
        assert!(app.activity.as_ref().unwrap().error);
        assert_eq!(app.game.stay.progress & t.bit(), 0);
        solve(&mut app, t);
        tap(&mut app, 0);
        assert!(!app.activity.as_ref().unwrap().won);
        solve(&mut app, t);
        app.action(Back);
    }
    assert_eq!(app.game.stay.progress, 63);
    press(&mut app, &[Back, Next, Confirm, Next, Confirm]);
    type_name(&mut app, "Alice");
    app.action(Confirm);
    assert_eq!(app.game.stay.progress, 0);
    station(&mut app, Storage, Backup);
    for i in [1, 2, 3] {
        tap(&mut app, i);
    }
    assert!(app.activity.as_ref().unwrap().error);
    solve(&mut app, Backup);
    app.action(Close);
    let mut again = dir.launch();
    assert_eq!(again.game.stay.progress, Backup.bit());
    assert_eq!(again.game.stay.zone, Storage);
    press(&mut again, &[Next, Confirm, Next, Confirm]);
    assert_eq!(again.profile().unwrap().name, "Zoé");
    assert_eq!(again.game.stay.progress, 63);
    assert_eq!(again.game.stay.zone, Ethernet);
    assert_eq!(dir.launch().game.stay.progress, 63);
}

#[test]
fn school_guide_rooms_three_network_stations_and_secure_door() {
    let dir = Scratch::new();
    let mut app = first_player(&dir);
    station(&mut app, School, Guide);
    tap(&mut app, 1);
    assert_eq!(app.game.stay.zone, School);
    press(&mut app, &[Space, Confirm]);
    travel(&mut app, V::default(), 165);
    assert_eq!(app.game.stay.zone, Passage);
    for z in [Passage, Workshop, Cyber, Tne, Meeting, Fed, Lab, Corridor] {
        for &p in z.spots() {
            app.game.go(z, p.at, Face::Up);
            assert_eq!(app.game.nearby(), Some(p));
            app.action(Click(400, if p.at.1 < 235. { 397 } else { 90 }));
            match p.interaction {
                Interaction::Travel(dest, _, _) => assert_eq!(app.game.stay.zone, dest),
                Interaction::Start(t) => {
                    assert_eq!(app.activity.as_ref().unwrap().task, t);
                    app.action(Back);
                }
            }
        }
    }
    station(&mut app, Lab, Ip6);
    assert!(app.activity.as_ref().unwrap().locked);
    app.action(Back);
    for t in [Ip4, Ip6, Routing] {
        station(&mut app, Lab, t);
        solve(&mut app, t);
        app.action(Back);
    }
    station(&mut app, Corridor, Wires);
    solve(&mut app, Wires);
    tap(&mut app, 0);
    assert_eq!(app.game.stay.zone, Passage);
    assert_eq!(dir.launch().game.stay.progress, 0xfc0);
}

// Search on a grid finer than the narrowest wall, not just at teleport anchors.
#[test]
fn doorways_and_stations_connect_to_the_walkable_floor() {
    use crate::world::Game;
    use std::collections::{HashSet, VecDeque};
    fn check(zone: Zone, start: V, targets: Vec<V>) {
        let g = Game::in_zone(zone);
        let mut q = VecDeque::from([(0, 0)]);
        let mut visited = HashSet::new();
        let mut remaining = targets;
        while let Some((x, y)) = q.pop_front() {
            if !visited.insert((x, y)) {
                continue;
            }
            let p = start + V(x as f32 * 20., y as f32 * 20.);
            if !g.can_stand(p) {
                continue;
            }
            remaining.retain(|&t| (p - t).length() > 45.);
            if remaining.is_empty() {
                return;
            }
            q.extend([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]);
        }
        panic!("{zone:?} unreachable: {remaining:?}");
    }
    check(Place, START, ENTRANCES.iter().map(|e| e.outside).collect());
    for e in ENTRANCES {
        let mut targets = vec![e.exit];
        targets.extend(e.room.spots().iter().map(|p| p.at));
        check(e.room, e.spawn, targets);
    }
    for (z, pos) in [
        (Passage, V(500., 350.)),
        (Workshop, V(1300., 1600.)),
        (Lab, V(1000., 1370.)),
        (Tne, V(1200., 1400.)),
        (Meeting, V(900., 1100.)),
        (Cyber, V(1000., 1210.)),
        (Fed, V(1200., 1500.)),
        (Corridor, V(500., 1550.)),
    ] {
        check(z, pos, z.spots().iter().map(|s| s.at).collect());
    }
}

#[test]
fn studio_and_tower_are_profile_local_across_restarts() {
    let dir = Scratch::new();
    let mut app = first_player(&dir);
    for (zone, task) in [(Hardware, Ram), (Web, Heading)] {
        station(&mut app, zone, task);
        solve(&mut app, task);
        app.action(Back);
    }
    press(&mut app, &[Back, Next, Confirm, Next, Confirm]);
    type_name(&mut app, "Alice");
    app.action(Confirm);
    assert_eq!(app.game.stay.progress, 0);
    station(&mut app, Web, WebLink);
    solve(&mut app, WebLink);
    app.action(Close);
    let mut again = dir.launch();
    assert_eq!(again.game.stay.progress, WebLink.bit());
    press(&mut again, &[Next, Confirm, Next, Confirm]);
    assert_eq!(again.profile().unwrap().name, "Zoé");
    assert_eq!(again.game.stay.progress, Ram.bit() | Heading.bit());
    assert_eq!(dir.launch().game.stay.progress, Ram.bit() | Heading.bit());
}
#[test]
fn a_pre_studio_save_is_relocated_only_when_needed() {
    let dir = Scratch::new();
    let app = first_player(&dir);
    let file = dir.profile(&app);
    let record=format!("CIEL PROFILE 4\nid={:016x}\nname=Zoé\nx=3690\ny=875\nface=up\nroom=courtyard\nreserved=false\nclues=0\nrepaired=false\nprogress=31\n",app.profile().unwrap().id);
    fs::write(&file, &record).unwrap();
    let app = dir.launch();
    assert_eq!(app.game.pos, V(3690., 1053.));
    assert!(app.game.can_stand(app.game.pos));
    assert_eq!(app.game.stay.progress, 31);
    assert_eq!(fs::read_to_string(file).unwrap(), record);
}

#[test]
fn disk_swap_never_ejects_a_healthy_drive() {
    let dir = Scratch::new();
    let mut app = first_player(&dir);
    station(&mut app, Storage, Disk);
    for i in [0, 4] {
        tap(&mut app, i);
    }
    assert!(app.activity.as_ref().unwrap().error);
    for i in [2, 4, 4, 1] {
        tap(&mut app, i);
    }
    assert!(app.activity.as_ref().unwrap().error);
    assert_eq!(dir.launch().game.stay.progress, 0);
    for i in [2, 4] {
        tap(&mut app, i);
    }
    assert_eq!(dir.launch().game.stay.progress, Disk.bit());
}
#[test]
fn editor_keyboard_navigation_and_wrong_text_can_be_repaired() {
    let dir = Scratch::new();
    let mut app = first_player(&dir);
    station(&mut app, Web, Heading);
    app.action(Text(' ')); // SDL copy of the opening key
    press(
        &mut app,
        &[Erase, Text('1'), Cursor(true), Next, Text('d'), Confirm],
    );
    assert!(app.activity.as_ref().unwrap().error);
    app.action(Erase);
    for _ in 0..13 {
        app.action(Cursor(true));
    }
    press(&mut app, &[Erase, Text('1'), Confirm]);
    assert!(app.activity.as_ref().unwrap().won);
    assert_eq!(dir.launch().game.stay.progress, Heading.bit());
}

#[test]
fn home_guide_resume_and_shared_settings_survive_relaunch() {
    let dir = Scratch::new();
    let mut app = dir.launch();
    app.action(Click(585, 280));
    assert_eq!(app.panel, Panel::Guide);
    press(&mut app, &[Click(720, 25), Help, Back, Click(208, 278)]);
    type_name(&mut app, "Mia");
    station(&mut app, Hardware, Ram);
    solve(&mut app, Ram);
    press(&mut app, &[Back, Back, Click(550, 405)]);
    assert_eq!(app.page, Page::Menu);
    assert_eq!(crate::menu::progress(&app), (1, 13));
    let original = fs::read(dir.profile(&app)).unwrap();
    press(
        &mut app,
        &[Click(555, 404), Click(350, 147), Click(344, 248)],
    );
    assert_eq!(app.panel, Panel::Settings);
    assert!(app.game.reduce_motion);
    app.apply_display(|yes| {
        assert!(yes);
        Ok(())
    });
    press(&mut app, &[Click(720, 27), Close]);
    let mut again = dir.launch();
    assert!(again.game.reduce_motion && again.fullscreen);
    assert_eq!(fs::read(dir.profile(&again)).unwrap(), original);
    assert_eq!(crate::menu::progress(&again), (1, 13));
    press(&mut again, &[Help, Confirm, Click(210, 278)]);
    assert_eq!(again.page, Page::Play);
    assert_eq!(again.game.stay.zone, Hardware);
    assert_eq!(again.game.pos, V(376., 532.));
}

#[test]
fn progress_ignores_partial_lock_and_tracks_selected_profile() {
    let dir = Scratch::new();
    let mut app = first_player(&dir);
    app.game.stay.progress = 0xE00 | Heading.bit() | Ip4.bit() | Ssd.bit();
    press(&mut app, &[Back, Click(550, 405)]);
    assert_eq!(crate::menu::progress(&app), (3, 13));
    press(&mut app, &[Click(400, 405), Click(400, 312)]);
    type_name(&mut app, "Alice");
    assert_eq!(crate::menu::progress(&app), (0, 13));
    press(&mut app, &[Click(400, 405), Next, Confirm]);
    assert_eq!(crate::menu::progress(&app), (3, 13));
}

#[test]
fn cropped_ground_covers_the_view_and_preserves_pixel_alignment() {
    use crate::platform::Rect;
    let full = Rect::new(0, 0, 1507, 1020);
    for height in [308, 390] {
        let view = Rect::new(14, 54, 772, height);
        for n in 0..=3074 - view.w {
            let x = view.x - n;
            let y = view.y - n.min(2081 - height);
            let (src, dst) = crate::courtyard_crop(full, x, y, view);
            assert!(src.x >= 0 && src.y >= 0 && src.x + src.w <= full.w && src.y + src.h <= full.h);
            assert!(dst.x <= view.x && dst.y <= view.y);
            assert!(dst.x + dst.w >= view.x + view.w && dst.y + dst.h >= view.y + view.h);
            assert_eq!(src.x * 51, (dst.x - x) * 25);
            assert_eq!(src.y * 51, (dst.y - y) * 25);
        }
    }
}

#[test]
fn room_retention_is_bounded_and_launcher_releases_it() {
    use crate::{keep_room, platform::Rect};
    let small = Rect::new(0, 0, 1400, 920);
    assert!(keep_room(Hardware, small, Place, Page::Play));
    assert!(!keep_room(Hardware, small, Web, Page::Play));
    assert!(!keep_room(Hardware, small, Place, Page::Menu));
    assert!(!keep_room(
        Hall,
        Rect::new(0, 0, 2048, 1344),
        Place,
        Page::Play
    ));
}

#[test]
fn unchanged_sprite_does_not_dirty_a_frame_but_walk_and_water_do() {
    use crate::layers;
    let dir = Scratch::new();
    let mut app = first_player(&dir);
    app.performance = false;
    let initial = layers(&app);
    for _ in 0..4 {
        app.tick(V::default(), false, true);
    }
    assert_eq!(layers(&app), initial);
    app.tick(V::default(), false, true);
    assert_ne!(layers(&app), initial);
    app.game.reduce_motion = true;
    let still = layers(&app);
    for _ in 0..120 {
        app.tick(V::default(), false, true);
    }
    assert_eq!(layers(&app), still);
    app.tick(V(1., 0.), false, true);
    assert_ne!(layers(&app), still);
}

#[test]
fn performance_halves_spray_only_and_persists() {
    let dir = Scratch::new();
    let mut app = first_player(&dir);
    assert!(app.performance);
    for _ in 0..6 {
        app.tick(V::default(), false, true);
    }
    assert_eq!(app.water_frame(), 0);
    for _ in 0..5 {
        app.tick(V::default(), false, true);
    }
    assert_eq!(app.water_frame(), 2);
    press(
        &mut app,
        &[Back, Click(550, 405), Click(554, 401), Click(600, 152)],
    );
    assert!(!app.performance && !dir.launch().performance);
    assert!(!app.game.reduce_motion);
    app.action(Confirm);
    assert!(dir.launch().performance);
}
#[test]
fn touch_drag_stops_on_release_pause_and_door() {
    let dir = Scratch::new();
    let mut app = first_player(&dir);
    press(&mut app, &[Touch(200, 280), Drag(280, 280)]);
    app.tick(V::default(), false, true);
    assert!(app.game.pos.0 > START.0);
    for end in [Release, PauseKey, Space] {
        press(&mut app, &[Touch(200, 280), Drag(280, 280), end]);
        if app.page == Page::Pause {
            app.action(Back);
        }
        let before = app.game.pos;
        app.tick(V::default(), false, true);
        assert_eq!(app.game.pos, before);
    }
}

#[test]
fn config_needs_successful_ping() {
    let dir = Scratch::new();
    let mut app = first_player(&dir);
    station(&mut app, Lab, Ip4);
    for i in [0, 0, 1, 2, 2, 2, 3, 1, 2, 4] {
        tap(&mut app, i);
    }
    assert!(app.activity.as_ref().unwrap().error);
    assert_eq!(dir.launch().game.stay.progress, 0);
    for i in [0, 3, 4] {
        tap(&mut app, i);
    }
    assert!(app.activity.as_ref().unwrap().won);
    assert_eq!(dir.launch().game.stay.progress, Ip4.bit());
}

#[test]
fn hdmi_repair_retry_replay_and_upgrade() {
    let dir = Scratch::new();
    let mut app = first_player(&dir);
    station(&mut app, Hardware, Video);
    let path = dir.profile(&app);
    assert!(fs::read_to_string(&path)
        .unwrap()
        .starts_with("CIEL PROFILE 4"));
    for i in [1, 5, 0, 5, 1, 5] {
        tap(&mut app, i);
        assert_eq!(
            app.activity.as_ref().unwrap().error,
            i == 5 || (i == 1 && app.activity.as_ref().unwrap().display.output == Some(0))
        );
    }
    assert_eq!(dir.launch().game.stay.progress, 0);
    for i in [3, 2, 5] {
        tap(&mut app, i);
    }
    assert!(app.activity.as_ref().unwrap().won);
    tap(&mut app, 0);
    solve(&mut app, Video);
    assert!(fs::read_to_string(path)
        .unwrap()
        .starts_with("CIEL PROFILE 6"));
    let again = dir.launch();
    assert_eq!(again.game.stay.progress, Video.bit());
    assert_eq!(crate::menu::progress(&again), (1, 13));
}

#[test]
fn handheld_keyboard_and_test_panel() {
    let dir = Scratch::new();
    let mut app = dir.launch();
    press(&mut app, &[Click(550, 400), Select]);
    assert_eq!(app.panel, Panel::Test);
    press(
        &mut app,
        &[Click(200, 265), Confirm, Vertical(true), Text('a')],
    );
    assert_eq!(app.panel, Panel::Test);
    assert!(app.profiles.is_empty());
    press(&mut app, &[Click(707, 23), Click(400, 317)]);
    assert_eq!(app.panel, Panel::Test);
    press(
        &mut app,
        &[
            Back,
            Back,
            Click(201, 279),
            Help,
            Cursor(true),
            PadAccept,
            Erase,
            Help,
            PadAccept,
        ],
    );
    assert_eq!(app.input, "Z");
    for _ in 0..7 {
        app.action(Cursor(true));
    }
    app.action(PadAccept);
    for _ in 0..3 {
        app.action(Vertical(true));
    }
    for _ in 0..4 {
        app.action(Cursor(false));
    }
    press(&mut app, &[PadAccept, Select]);
    assert_eq!(dir.launch().profile().unwrap().name, "Zoé");
    assert_eq!(app.page, Page::Play);
}

#[test]
fn repair_wrong_network_retry_replay_exit_and_two_profiles() {
    let dir = Scratch::new();
    let mut app = first_player(&dir);
    station(&mut app, Ethernet, Repair);
    for i in [5, 0, 3, 4, 0, 2, 4, 5] {
        tap(&mut app, i);
    }
    assert!(app.activity.as_ref().unwrap().error);
    assert_eq!(dir.launch().game.stay.progress, 0);
    for i in [0, 1, 5] {
        tap(&mut app, i);
    }
    assert!(app.activity.as_ref().unwrap().error);
    for i in [4, 5] {
        tap(&mut app, i);
    }
    assert!(app.activity.as_ref().unwrap().first_badge);
    assert!(fs::read_to_string(dir.profile(&app))
        .unwrap()
        .starts_with("CIEL PROFILE 7"));
    assert_eq!(dir.launch().game.stay.progress, Repair.bit());
    for i in [0, 0, 1, 4, 5] {
        tap(&mut app, i);
    }
    let a = app.activity.as_ref().unwrap();
    assert!(a.won && !a.first_badge);
    app.action(Back);
    travel(&mut app, V(0., 1.), 60);
    app.action(Space);
    assert_eq!(app.game.stay.zone, Place);
    press(&mut app, &[Back, Next, Confirm, Next, Confirm]);
    type_name(&mut app, "Alice");
    assert_eq!(crate::menu::progress(&app), (0, 13));
    let mut restart = dir.launch();
    assert_eq!(restart.game.stay.progress, 0);
    press(&mut restart, &[Next, Confirm, Next, Confirm]);
    assert_eq!(crate::menu::progress(&restart), (1, 13));
    assert_eq!(restart.game.stay.zone, Place);
}
#[test]
fn every_badge_is_unique_and_door_wires_never_count() {
    let mut bits = 0;
    for task in [
        Ram, Ssd, Disk, Backup, Port, Link, Ip4, Ip6, Routing, Heading, WebLink, Video, Repair,
    ] {
        assert_eq!(task.bit().count_ones(), 1);
        assert_eq!(task.bit() & bits, 0);
        bits |= task.bit();
    }
    assert_eq!(bits, 0xf1ff);
}

#[test]
fn investigations_require_evidence_a_fresh_repair_and_signature() {
    use crate::cases::{CASES, DIAG, PROOF};
    let d = Scratch::new();
    let mut a = first_player(&d);
    press(&mut a, &[Back, Click(550, 405)]);
    for (i, c) in CASES.iter().enumerate() {
        press(
            &mut a,
            &[
                Touch(95, 390),
                Touch(100, 145 + 80 * i as i32),
                Touch(595, 384),
            ],
        );
        assert_eq!(a.game.stay.zone, c.zone);
        assert!(a.game.can_stand(a.game.pos));
        a.action(PadAccept);
        assert_eq!(a.panel, Panel::Desk);
        let at = a.game.pos;
        walk(&mut a, V(1., 0.));
        assert_eq!(at, a.game.pos);
        press(&mut a, &[Touch(80, 191), Touch(325, 191), Touch(444, 375)]);
        assert!(a.message.is_some());
        assert_eq!(a.journal.notes[i], 3);
        press(
            &mut a,
            &[
                Help,
                Help,
                Touch(610, 191),
                Touch(80 + 248 * ((c.fault + 1) % 3) as i32, 195),
                Touch(460, 380),
            ],
        );
        assert!(a.message.is_some());
        assert_eq!(a.journal.notes[i], 7);
        press(
            &mut a,
            &[Touch(80 + 248 * c.fault as i32, 190), Touch(440, 370)],
        );
        assert_eq!(a.journal.notes[i], 7 | DIAG);
        a.action(PadAccept);
        solve(&mut a, c.task);
        a.action(Confirm);
        assert_eq!(a.journal.notes[i], 7 | DIAG | PROOF);
        assert_eq!(a.journal.medals & (1 << i), 0);
        a = d.launch();
        press(
            &mut a,
            &[
                Click(100, 380),
                Click(100, 140 + 80 * i as i32),
                Confirm,
                Space,
                Confirm,
            ],
        );
        if i == 1 || i == 2 {
            assert!(!a.case.awarded);
            assert!(a.message.is_some());
            if i == 1 {
                press(&mut a, &[Touch(115, 304), Touch(568, 304)])
            } else {
                for _ in 0..4 {
                    a.action(Touch(568, 305))
                }
            }
            a.action(Touch(397, 384));
        }
        assert!(a.case.awarded);
        assert_eq!(a.journal.notes[i], 0);
        assert_eq!(a.journal.medals, (2 << i) - 1);
        press(&mut a, &[PadAccept, Back, Click(550, 400)]);
        assert_eq!(a.page, Page::Menu);
    }
    press(&mut a, &[Click(705, 391), Click(440, 350), Back]);
    assert_eq!(d.launch().journal.theme, 2);
    press(
        &mut a,
        &[
            Click(90, 380),
            Click(120, 145),
            Confirm,
            Space,
            Click(440, 380),
        ],
    );
    assert_eq!(a.panel, Panel::Desk);
    assert!(a.activity.is_none());
    assert_eq!(a.journal.medals, 15);
    press(
        &mut a,
        &[Back, Back, Click(550, 400), Click(400, 400), Next, Confirm],
    );
    type_name(&mut a, "Lina");
    assert_eq!(a.journal, Default::default());
}
#[test]
fn journal_audio_backup_and_corruption() {
    let d = Scratch::new();
    let mut a = first_player(&d);
    press(
        &mut a,
        &[
            Back,
            Click(550, 404),
            Click(550, 401),
            Click(575, 384),
            Click(165, 384),
        ],
    );
    assert!(d.launch().audio);
    assert!(fs::read_dir(d.0.join("saves"))
        .unwrap()
        .flatten()
        .any(|e| e.file_name().to_string_lossy().starts_with("copie-")));
    let path = d.0.join(format!(
        "saves/journal-{:016x}.ciel",
        a.profile().unwrap().id
    ));
    fs::write(&path, "corrompu").unwrap();
    let mut b = d.launch();
    assert!(b.message.is_some());
    let mut next = b.journal;
    next.notes[0] = 1;
    assert!(!b.update_journal(next));
    assert_eq!(fs::read_to_string(path).unwrap(), "corrompu");
}

use crate::touch::{
    Id,
    Phase::{self, Down, Move, Up},
};
fn finger(app: &mut App, n: i64, phase: Phase, x: i32, y: i32) {
    app.action(Pointer(Id(5, n), phase, x, y));
}
fn press_screen(app: &mut App, x: i32, y: i32) {
    for phase in [Down, Up] {
        finger(app, 1, phase, x, y);
    }
}
fn player_touch(dir: &Scratch) -> App {
    let mut a = first_player(dir);
    a.touch.options.enabled = true;
    a
}
fn drag_to(app: &mut App, from: (i32, i32), to: (i32, i32)) {
    finger(app, 2, Down, from.0, from.1);
    finger(app, 2, Move, to.0, to.1);
    assert!(app.touch.carried().is_some());
    finger(app, 2, Up, to.0, to.1);
    assert!(app.touch.carried().is_none());
}
fn on_map(app: &mut App, pos: V, dy: i32) {
    let delta = (pos - app.game.camera(772, 390)) * app.game.stay.zone.map().zoom;
    press_screen(
        app,
        400 + delta.0.round() as i32,
        249 + delta.1.round() as i32 + dy,
    );
}
#[test]
fn touch_settings_restart_hide_and_malformed_file() {
    let dir = Scratch::new();
    let mut a = dir.launch();
    for (x, y) in [
        (558, 373),
        (620, 316),
        (200, 147),
        (590, 150),
        (190, 246),
        (560, 250),
    ] {
        press_screen(&mut a, x, y);
    }
    let opt = dir.launch().touch.options;
    assert!(opt.enabled && !opt.visible);
    assert_eq!((opt.size, opt.opacity), (2, 2));
    press_screen(&mut a, 170, 152);
    assert!(!dir.launch().touch.options.enabled);
    let path = dir.0.join("saves/tactile.ciel");
    fs::write(&path, "CIEL TOUCH 1\nenabled=").unwrap();
    let mut b = dir.launch();
    assert!(b.message.is_some());
    for (x, y) in [(555, 380), (620, 313), (160, 142)] {
        press_screen(&mut b, x, y)
    }
    assert_eq!(fs::read_to_string(path).unwrap(), "CIEL TOUCH 1\nenabled=");
}

#[test]
fn touch_all_facades_and_return_without_reentry() {
    let dir = Scratch::new();
    let mut a = player_touch(&dir);
    for e in ENTRANCES {
        a.game.restore(e.outside, Face::Up);
        on_map(&mut a, e.outside, if e.room == A { 10 } else { -50 });
        assert_eq!(a.game.stay.zone, e.room);
        on_map(&mut a, e.exit, -14);
        assert_eq!(a.game.stay.zone, Place, "{:?}", e.room);
        assert_eq!(a.game.pos, e.landing);
        for _ in 0..5 {
            a.tick(V::default(), false, false);
        }
        assert_eq!(a.game.stay.zone, Place);
        assert!(a.game.can_stand(a.game.pos));
    }
}

#[test]
fn touch_all_thirteen_stations_and_actors() {
    let dir = Scratch::new();
    let mut a = player_touch(&dir);
    for (z, t) in [
        (Hardware, Ram),
        (Hardware, Ssd),
        (Hardware, Video),
        (Storage, Disk),
        (Storage, Backup),
        (Ethernet, Link),
        (Ethernet, Repair),
        (Ethernet, Port),
        (Web, Heading),
        (Web, WebLink),
        (Lab, Ip4),
        (Lab, Ip6),
        (Lab, Routing),
        (School, Guide),
    ] {
        let at = z
            .spots()
            .iter()
            .find(|p| p.interaction == Interaction::Start(t))
            .unwrap()
            .at;
        a.game.go(z, at, Face::Up);
        let point = match t {
            Ram => V(214., 447.),
            Heading => V(400., 472.),
            _ => at,
        };
        on_map(&mut a, point, -25);
        assert_eq!(a.activity.as_ref().map(|d| d.task), Some(t));
        assert!(!a.virtual_pad());
        if t != Guide {
            solve(&mut a, t)
        }
        press_screen(&mut a, 703, 38);
        assert!(a.activity.is_none());
    }
    assert_eq!(crate::menu::progress(&dir.launch()), (13, 13));
}

#[test]
fn touch_drops_only_on_valid_parts_and_never_validate_by_release() {
    let dir = Scratch::new();
    let mut a = player_touch(&dir);
    station(&mut a, Hardware, Ram);
    for &(x, y) in &RAM_STEPS[..4] {
        press_screen(&mut a, x, y);
    }
    drag_to(&mut a, (354, 190), (630, 157));
    assert_eq!(a.activity.as_ref().unwrap().bench.as_ref().unwrap().mat, 1);
    press_screen(&mut a, 700, 34);
    station(&mut a, Ethernet, Repair);
    drag_to(&mut a, (120, 263), (610, 316));
    assert!(a.activity.as_ref().unwrap().error);
    drag_to(&mut a, (120, 263), (614, 181));
    assert_eq!(a.activity.as_ref().unwrap().repair.socket, Some(0));
    press_screen(&mut a, 109, 343);
    press_screen(&mut a, 608, 400);
    assert!(a.activity.as_ref().unwrap().won);
    press_screen(&mut a, 710, 31);
    station(&mut a, Ethernet, Link);
    drag_to(&mut a, (148, 154), (702, 27));
    assert_eq!(a.activity.as_ref().unwrap().cables, [None; 3]);
    drag_to(&mut a, (148, 154), (123, 310));
    drag_to(&mut a, (401, 150), (284, 310));
    assert_eq!(
        a.activity.as_ref().unwrap().cables,
        [Some(0), Some(1), None]
    );
    assert!(!a.activity.as_ref().unwrap().won);
    press_screen(&mut a, 600, 403);
    assert!(a.activity.as_ref().unwrap().won);
}

#[test]
fn touch_hold_delete_release_and_controls_without_overlay() {
    let dir = Scratch::new();
    let mut a = dir.launch();
    a.touch.options.enabled = true;
    a.touch.options.visible = false;
    press_screen(&mut a, 220, 272);
    for _ in 0..5 {
        press_screen(&mut a, 82, 233);
    }
    finger(&mut a, 1, Down, 536, 447);
    for _ in 0..37 {
        a.tick(V::default(), false, false)
    }
    finger(&mut a, 1, Up, 536, 447);
    for _ in 0..40 {
        a.tick(V::default(), false, false)
    }
    assert_eq!(a.input, "aa");
    press_screen(&mut a, 689, 443);
    assert!(a.exploring() && !a.virtual_pad());
    finger(&mut a, 1, Down, 100, 359);
    finger(&mut a, 1, Move, 150, 359);
    a.tick(V::default(), false, false);
    assert!(a.game.pos.0 > START.0);
    finger(&mut a, 1, Up, 155, 359);
    let p = a.game.pos;
    a.tick(V::default(), false, false);
    assert_eq!(p, a.game.pos);
}

#[test]
fn touch_stick_does_not_follow_the_other_finger_or_survive_a_door() {
    let dir = Scratch::new();
    let mut a = player_touch(&dir);
    finger(&mut a, 1, Down, 100, 359);
    finger(&mut a, 1, Move, 142, 359);
    finger(&mut a, 2, Down, 694, 299);
    finger(&mut a, 2, Move, 64, 359);
    assert_eq!(a.touch.direction(), V(1., 0.));
    assert!(a.touch.keys[2].is_some());
    finger(&mut a, 1, Up, 152, 359);
    assert_eq!(a.touch.direction(), V::default());
    assert!(a.touch.keys[2].is_some());
    finger(&mut a, 2, Up, 52, 359);
    a.game.restore(V(560., 1310.), Face::Up);
    finger(&mut a, 1, Down, 100, 307);
    finger(&mut a, 2, Down, 746, 350);
    assert_eq!(a.game.stay.zone, Hardware);
    finger(&mut a, 1, Move, 101, 313);
    assert_eq!(a.touch.direction(), V::default());
    finger(&mut a, 1, Up, 103, 309);
    finger(&mut a, 2, Up, 746, 350);
    press_screen(&mut a, 695, 401);
    assert_eq!(a.page, Page::Pause);
    assert!(!a.virtual_pad());
}

#[test]
fn map_touch_stops_stick_and_pad_zoom_does_not_move_player() {
    let dir = Scratch::new();
    let mut a = player_touch(&dir);
    let at = a.game.pos;
    finger(&mut a, 2, Down, 146, 359);
    assert_ne!(a.touch.direction(), V::default());
    press_screen(&mut a, 715, 164);
    assert_eq!(a.activity.as_ref().unwrap().task, Task::Plan);
    assert_eq!(a.touch.direction(), V::default());
    finger(&mut a, 2, Up, 146, 359);
    press_screen(&mut a, 80, 232);
    press_screen(&mut a, 650, 332);
    press_screen(&mut a, 655, 389);
    press(&mut a, &[Cursor(true), PadAccept, Vertical(false)]);
    for _ in 0..10 {
        a.tick(V(1., 0.), true, true);
    }
    press_screen(&mut a, 706, 37);
    assert!(a.activity.is_none());
    assert_eq!(a.game.pos, at);
    for enter in [Help, Select] {
        a.action(enter);
        assert_eq!(a.activity.as_ref().unwrap().task, Task::Plan);
        a.action(Back);
        assert!(a.activity.is_none());
    }
}
