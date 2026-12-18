//! Keyboard flow. Only the active page receives input. Disk I/O is restricted
//! to startup and explicit menu actions, never to the simulation loop.
use crate::storage::{check_new_name, name_char, Profile, Store, MAX_NAME};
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
    Quit,
}

pub const MENU: &[Choice] = &[
    Choice::Play,
    Choice::Profiles,
    Choice::Settings,
    Choice::Quit,
];

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Action {
    Previous,
    Next,
    Confirm,
    Space,
    Back,
    PauseKey,
    Close,
    Discard,
    Text(char),
    Erase,
}

pub struct App {
    pub game: Game,
    pub page: Page,
    pub panel: Panel,
    pub menu: usize,
    pub profiles: Vec<Profile>,
    pub cursor: usize,
    pub input: String,
    pub message: Option<&'static str>,
    pub damaged: usize,
    pub save_failed: bool,
    active: Option<usize>,
    store: Store,
}

impl App {
    pub fn new(store: Store) -> Self {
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
                    game.restore(p.pos, p.face);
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
            page: Page::Menu,
            panel: Panel::None,
            menu: 0,
            profiles,
            cursor: 0,
            input: String::new(),
            message,
            damaged,
            save_failed: false,
            active,
            store,
        }
    }

    pub fn profile(&self) -> Option<&Profile> {
        self.active.map(|i| &self.profiles[i])
    }

    pub fn tick(&mut self, movement: V, sprint: bool, water_visible: bool) {
        if self.page == Page::Play {
            self.game.tick(movement, sprint, water_visible);
        }
    }

    fn save(&mut self) -> bool {
        let Some(i) = self.active else { return true };
        let profile = &self.profiles[i];
        if profile.pos == self.game.pos && profile.face == self.game.face {
            return true;
        }
        match self.store.save(profile, &self.game) {
            Ok(updated) => {
                self.profiles[i] = updated;
                true
            }
            Err(e) => {
                eprintln!("Sauvegarde du profil {:016x} impossible : {e}", profile.id);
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
        self.game.restore(p.pos, p.face);
        self.active = Some(index);
        self.panel = Panel::None;
        self.menu = 0;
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

    fn menu_action(&mut self, action: Action) {
        use Action::*;
        match action {
            Previous | Next => Self::navigate(&mut self.menu, MENU.len(), action),
            Back | PauseKey if self.page == Page::Pause => self.page = Page::Play,
            Back => self.page = Page::Quit,
            Confirm | Space => match MENU[self.menu] {
                Choice::Quit => self.page = Page::Quit,
                Choice::Profiles => self.show_profiles(),
                Choice::Settings => {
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
        if self.page == Page::Play {
            if matches!(action, Back | PauseKey) {
                self.game.stop();
                self.page = Page::Pause;
                self.menu = 0;
                self.save();
            }
            return;
        }
        match self.panel {
            Panel::None => self.menu_action(action),
            Panel::Settings => match action {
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
                    self.message = None;
                    self.panel = if launch { Panel::None } else { Panel::Profiles };
                }
                _ => {}
            },
        }
    }
}
