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
        App::new(Store(self.0.join("saves")))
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
