//! Launcher and game input. Only the active page receives input. Disk I/O is restricted
//! to startup and explicit menu actions, never to the simulation loop.
use crate::activities::{Activity, Event};
use crate::rooms::Zone;
use crate::storage::{check_new_name, name_char, Profile, Store, MAX_NAME};
use crate::world::Face;
use crate::world::{Game, V};

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Page {
    Menu,
    Play,
    Pause,
    Quit,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Panel {
    Guide,
    Test,
    None,
    Profiles,
    Settings,
    Create { launch: bool },
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Choice {
    Play,
    Profiles,
    Settings,
    Home,
    Quit,
}

pub const LAUNCHER: &[Choice] = &[
    Choice::Home,
    Choice::Play,
    Choice::Profiles,
    Choice::Settings,
    Choice::Quit,
];
pub const MENU: &[Choice] = &[
    Choice::Play,
    Choice::Profiles,
    Choice::Settings,
    Choice::Home,
    Choice::Quit,
];

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Action {
    Help,
    Select,
    PadAccept,
    Cursor(bool),
    Previous,
    Next,
    Confirm,
    Space,
    Back,
    PauseKey,
    Close,
    Discard,
    Fullscreen,
    Vertical(bool),
    Click(i32, i32),
    Touch(i32, i32),
    Drag(i32, i32),
    Release,
    Shift,
    Text(char),
    Erase,
}

pub struct App {
    pub game: Game,
    pub activity: Option<Activity>,
    pub escort: u8,
    pub fullscreen: bool,
    pub change_display: bool,
    pub setting: usize,
    pub key_focus: Option<(usize, usize)>,
    pub feedback: &'static str,
    pub performance: bool,
    pub page: Page,
    pub panel: Panel,
    pub menu: usize,
    pub profiles: Vec<Profile>,
    pub cursor: usize,
    pub input: String,
    pub shift: bool,
    pub message: Option<&'static str>,
    pub damaged: usize,
    pub save_failed: bool,
    drag: Option<(V, V)>,
    active: Option<usize>,
    store: Store,
}

impl App {
    pub fn new(store: Store, compact_screen: bool) -> Self {
        let mut game = Game::new();
        let mut message = None;
        game.reduce_motion = store
            .reduce_motion()
            .unwrap_or_else(|e| {
                eprintln!("Lecture des paramètres : {e}");
                message = Some("Paramètres illisibles conservés. Réglages par défaut.");
                None
            })
            .unwrap_or(false);
        let (profiles, damaged) = store.profiles(&game).unwrap_or_else(|e| {
            eprintln!("Lecture des profils : {e}");
            message = Some("Dossier des profils inaccessible.");
            (Vec::new(), 0)
        });
        if damaged > 0 {
            message = Some("Profil illisible conservé. Sélectionne un profil valide.");
        }
        let active = match store.session() {
            Ok(Some(id)) => {
                let found = profiles.iter().position(|p| p.id == id);
                if let Some(i) = found {
                    let p = &profiles[i];
                    game.resume(p.stay, p.pos, p.face);
                } else {
                    message = Some("Dernier profil absent ou invalide. Choisis un autre profil.");
                }
                found
            }
            Ok(None) => None,
            Err(e) => {
                eprintln!("Lecture de la session : {e}");
                message = Some("Session illisible conservée. Sélection temporaire.");
                None
            }
        };
        Self {
            game,
            activity: None,
            escort: 0,
            fullscreen: store
                .fullscreen()
                .unwrap_or_else(|_| {
                    message = Some("Réglage d’affichage illisible, fichier conservé.");
                    None
                })
                .unwrap_or(compact_screen),
            change_display: false,
            setting: 0,
            key_focus: None,
            feedback: "Appuie sur une touche ou touche l’écran.",
            performance: store
                .performance()
                .unwrap_or_else(|_| {
                    message = Some("Mode performance illisible, fichier conservé.");
                    None
                })
                .unwrap_or(true),
            page: Page::Menu,
            panel: Panel::None,
            menu: 1,
            profiles,
            cursor: 0,
            input: String::new(),
            shift: false,
            message,
            damaged,
            drag: None,
            save_failed: false,
            active,
            store,
        }
    }

    pub fn profile(&self) -> Option<&Profile> {
        self.active.map(|i| &self.profiles[i])
    }

    pub fn water_frame(&self) -> i32 {
        let frame = (self.game.water * 12.) as i32;
        if self.performance {
            frame & !1
        } else {
            frame
        }
    }

    pub fn tick(&mut self, movement: V, sprint: bool, water_visible: bool) {
        if self.escort > 0 {
            self.escort -= 1;
        } else if self.page == Page::Play && self.activity.is_none() {
            let movement = if movement == V::default() {
                self.drag.map_or(movement, |(_, v)| v)
            } else {
                movement
            };
            self.game.tick(movement, sprint, water_visible);
        }
    }

    fn save(&mut self) -> bool {
        let Some(i) = self.active else { return true };
        let profile = &self.profiles[i];
        if profile.pos == self.game.pos
            && profile.face == self.game.face
            && profile.stay == self.game.stay
        {
            return true;
        }
        match self.store.save(profile, &self.game) {
            Ok(updated) => {
                self.profiles[i] = updated;
                true
            }
            Err(e) => {
                eprintln!("Sauvegarde du profil {:016x} impossible : {e}", profile.id);
                self.activity = None;
                self.game.stop();
                self.page = Page::Pause;
                self.menu = 0;
                self.escort = 0;
                self.save_failed = true;
                false
            }
        }
    }

    fn show_profiles(&mut self) {
        self.cursor = self.active.unwrap_or(0);
        self.panel = Panel::Profiles;
    }

    fn select(&mut self, index: usize, launch: bool) {
        let p = &self.profiles[index];
        if let Err(e) = self.store.verify(p) {
            eprintln!("Profil indisponible : {e}");
            self.message = Some("Profil manquant ou modifié. Relance le jeu.");
            return;
        }
        let result = self.store.select(p.id);
        self.game.resume(p.stay, p.pos, p.face);
        self.active = Some(index);
        self.panel = Panel::None;
        self.menu = 1;
        self.page = if launch && result.is_ok() {
            Page::Play
        } else {
            Page::Menu
        };
        self.message = result.err().map(|e| {
            eprintln!("Sélection non enregistrée : {e}");
            "Profil actif pour cette session seulement. Vérifie session.ciel."
        });
    }

    fn create(&mut self, launch: bool) {
        let name = self.input.trim();
        if let Err(msg) = check_new_name(name, &self.profiles) {
            self.message = Some(msg);
            return;
        }
        match self.store.create(name.to_owned()) {
            Ok(p) => {
                let sort_key = p.name.to_lowercase();
                let index = self
                    .profiles
                    .partition_point(|other| other.name.to_lowercase() < sort_key);
                if let Some(active) = &mut self.active {
                    if *active >= index {
                        *active += 1;
                    }
                }
                self.profiles.insert(index, p);
                self.input.clear();
                self.shift = false;
                self.show_profiles();
                self.select(index, launch);
            }
            Err(e) => {
                eprintln!("Création du profil : {e}");
                self.message = Some("Création impossible. Vérifie le dossier de sauvegarde.");
            }
        }
    }

    fn navigate(index: &mut usize, len: usize, action: Action) {
        let step = if action == Action::Previous {
            len - 1
        } else {
            1
        };
        *index = (*index + step) % len;
    }

    pub fn choices(&self) -> &'static [Choice] {
        if self.page == Page::Menu {
            LAUNCHER
        } else {
            MENU
        }
    }

    pub fn apply_display(&mut self, apply: impl FnOnce(bool) -> Result<(), String>) {
        if !self.change_display {
            return;
        }
        self.change_display = false;
        let new = !self.fullscreen;
        if let Err(e) = apply(new) {
            eprintln!("Affichage : {e}");
            self.message = Some("Impossible de changer le mode d’affichage.");
        } else {
            self.fullscreen = new;
            self.message = self
                .store
                .set_fullscreen(new)
                .err()
                .map(|_| "Mode temporaire. Vérifie display.ciel.");
        }
    }

    fn menu_action(&mut self, action: Action) {
        use Action::*;
        match action {
            Previous | Next => {
                let n = self.choices().len();
                Self::navigate(&mut self.menu, n, action)
            }
            Help if self.page == Page::Menu => self.panel = Panel::Guide,
            Back | PauseKey if self.page == Page::Pause => self.page = Page::Play,
            Back => self.page = Page::Quit,
            Confirm | Space => match self.choices()[self.menu] {
                Choice::Home => {
                    self.menu = 1;
                    self.page = Page::Menu;
                }
                Choice::Quit => self.page = Page::Quit,
                Choice::Profiles => self.show_profiles(),
                Choice::Settings => {
                    self.setting = 0;
                    self.panel = Panel::Settings;
                    self.message = None;
                }
                Choice::Play if self.active.is_some() => self.page = Page::Play,
                Choice::Play if self.profiles.is_empty() => {
                    self.message = None;
                    self.panel = Panel::Create { launch: true }
                }
                Choice::Play => self.show_profiles(),
            },
            _ => {}
        }
    }

    pub fn action(&mut self, action: Action) {
        use Action::*;
        if self.page == Page::Quit {
            return;
        }
        if matches!(self.panel, Panel::Create { .. }) {
            match action {
                Vertical(down) | Cursor(down) => {
                    let (r, c) = self.key_focus.unwrap_or((1, 0));
                    let row = if matches!(action, Vertical(_)) {
                        (r + if down { 1 } else { 5 }) % 6
                    } else {
                        r
                    };
                    let len = crate::menu::key_count(row);
                    let col = if r == row {
                        (c + if down { 1 } else { len - 1 }) % len
                    } else {
                        c.min(len - 1)
                    };
                    self.key_focus = Some((row, col));
                    return;
                }
                PadAccept => {
                    let (r, c) = self.key_focus.unwrap_or((1, 0));
                    self.action(crate::menu::key_action(r, c, self.shift));
                    return;
                }
                Help => {
                    self.action(Shift);
                    return;
                }
                Select => {
                    self.action(Confirm);
                    return;
                }
                _ => (),
            }
        } else {
            self.key_focus = None;
        }
        let action = match action {
            PadAccept => Confirm,
            Select if self.panel == Panel::Settings => {
                self.panel = Panel::Test;
                return;
            }
            Select
                if self.page == Page::Play
                    && self.activity.is_none()
                    && self.game.stay.zone == Zone::Place =>
            {
                Click(700, 140)
            }
            Select => Help,
            a => a,
        };
        // A gesture starts only on the free game surface. An interaction,
        // a transition or losing focus always releases the virtual stick.
        match action {
            Touch(x, y) => {
                let walking = self.page == Page::Play
                    && self.activity.is_none()
                    && self.escort == 0
                    && !self.save_failed
                    && (14..786).contains(&x)
                    && (172..444).contains(&y);
                self.action(Click(x, y));
                if walking && self.page == Page::Play && self.activity.is_none() {
                    self.drag = Some((V(x as f32, y as f32), V::default()));
                }
                return;
            }
            Drag(x, y) => {
                if let Some((origin, dir)) = &mut self.drag {
                    let delta = V(x as f32, y as f32) - *origin;
                    *dir = if delta.0.abs().max(delta.1.abs()) < 10. {
                        V::default()
                    } else {
                        delta * (1. / 40.)
                    };
                }
                return;
            }
            Release => {
                self.drag = None;
                return;
            }
            _ => self.drag = None,
        }
        if action == Fullscreen {
            self.change_display = !self.change_display;
            return;
        }
        let action = match action {
            Cursor(right)
                if !self
                    .activity
                    .as_ref()
                    .is_some_and(|a| a.editor.is_some() && !a.won) =>
            {
                if right {
                    Next
                } else {
                    Previous
                }
            }
            Vertical(down) if self.panel != Panel::Settings => {
                if down {
                    Next
                } else {
                    Previous
                }
            }
            a => a,
        };
        if self.save_failed {
            match action {
                Confirm => {
                    self.save_failed = false;
                    self.save();
                }
                Back => {
                    self.save_failed = false;
                    self.page = Page::Play;
                }
                Discard => self.page = Page::Quit,
                _ => {}
            }
            return;
        }
        if action == Close {
            if self.save() {
                self.page = Page::Quit;
            } else {
                self.page = Page::Pause;
            }
            return;
        }
        if self.escort > 0 {
            if matches!(action, Space | Confirm | Back | Click(..)) {
                self.escort = 0;
            }
            return;
        }
        if let Some(task) = &mut self.activity {
            let before = self.game.stay;
            match task.handle(action, &mut self.game.stay) {
                Event::StayHere => (),
                Event::Close => self.activity = None,
                Event::Escort | Event::Unlock => {
                    let escort = task.task == crate::activities::Task::Guide;
                    self.activity = None;
                    self.game.go(
                        Zone::Passage,
                        V(if escort { 500. } else { 250. }, 350.),
                        Face::Right,
                    );
                    if escort && !self.game.reduce_motion {
                        self.escort = 156;
                    }
                }
            }
            if before != self.game.stay {
                self.save();
            }
            return;
        }
        if let Click(x, y) = action {
            crate::menu::click(self, x, y);
            return;
        }
        if self.page == Page::Play {
            if matches!(action, Space | Confirm) {
                if let Some(door) = self.game.nearby() {
                    self.activity = self.game.interact(door);
                    self.save();
                }
            } else if matches!(action, Back | PauseKey) {
                self.game.stop();
                self.page = Page::Pause;
                self.menu = 0;
                self.save();
            }
            return;
        }
        match self.panel {
            Panel::None => self.menu_action(action),
            Panel::Guide => {
                if matches!(action, Help | Back | Confirm | Space) {
                    self.panel = Panel::None;
                }
            }
            Panel::Test => match action {
                Back => self.panel = Panel::Settings,
                _ => {
                    self.feedback = match action {
                        Next => "Direction suivante",
                        Previous => "Direction précédente",
                        Confirm => "Valider",
                        Space => "Espace",
                        Text(_) => "Clavier actif",
                        Erase => "Effacer",
                        _ => "Commande reçue",
                    }
                }
            },
            Panel::Settings => match action {
                Confirm | Space | Previous | Next if self.setting == 3 => self.panel = Panel::Test,
                Vertical(down) => self.setting = (self.setting + if down { 1 } else { 3 }) % 4,
                Confirm | Space | Previous | Next if self.setting == 2 => {
                    if self.store.set_performance(!self.performance).is_ok() {
                        self.performance = !self.performance;
                        self.message = None;
                    } else {
                        self.message = Some("Échec de l’enregistrement. Réglage inchangé.");
                    }
                }
                Confirm | Space | Previous | Next if self.setting == 1 => {
                    self.change_display = true
                }
                Back => {
                    self.panel = Panel::None;
                    self.message = None;
                }
                Confirm | Space | Previous | Next => {
                    let reduce = !self.game.reduce_motion;
                    match self.store.set_reduce_motion(reduce) {
                        Ok(()) => {
                            self.game.reduce_motion = reduce;
                            self.game.water = 0.;
                            self.message = None;
                        }
                        Err(e) => {
                            eprintln!("Enregistrement des paramètres : {e}");
                            self.message = Some("Échec de l'enregistrement. Réglage inchangé.");
                        }
                    }
                }
                _ => {}
            },
            Panel::Profiles => match action {
                Previous | Next => {
                    Self::navigate(&mut self.cursor, self.profiles.len() + 1, action)
                }
                Back => {
                    self.message = None;
                    self.panel = Panel::None;
                }
                Confirm | Space if self.cursor == self.profiles.len() => {
                    self.panel = Panel::Create { launch: false };
                    self.message = None;
                }
                Confirm | Space => self.select(self.cursor, false),
                _ => {}
            },
            Panel::Create { launch } => match action {
                Shift => self.shift = !self.shift,
                Text(c) => {
                    if self.input.is_empty() && c == ' ' {
                        return;
                    }
                    if !name_char(c) {
                        self.message = Some("Caractère non pris en charge.");
                    } else if self.input.chars().count() >= MAX_NAME {
                        self.message = Some("Limite de 16 caractères atteinte.");
                    } else {
                        self.input.push(c);
                        if c.is_alphabetic() {
                            self.shift = false;
                        }
                        self.message = None;
                    }
                }
                Erase => {
                    self.input.pop();
                    self.message = None;
                }
                Confirm => self.create(launch),
                Back => {
                    self.input.clear();
                    self.shift = false;
                    self.message = None;
                    self.panel = if launch { Panel::None } else { Panel::Profiles };
                }
                _ => {}
            },
        }
    }
}
