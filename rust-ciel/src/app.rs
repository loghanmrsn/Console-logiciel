//! Launcher and game input. Only the active page receives input. Disk I/O is restricted
//! to startup and explicit menu actions, never to the simulation loop.
use crate::activities::{Activity, Event};
use crate::journal::Journal;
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
    Badges,
    Controls,
    Manual,
    Guide,
    Shop,
    Desk,
    Cases,
    Test,
    None,
    Profiles,
    Settings,
    Create { launch: bool },
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Choice {
    Cases,
    Shop,
    Play,
    Profiles,
    Settings,
    Home,
    Quit,
}

pub const LAUNCHER: &[Choice] = &[
    Choice::Cases,
    Choice::Play,
    Choice::Profiles,
    Choice::Settings,
    Choice::Shop,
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
    Pointer(crate::touch::Id, crate::touch::Phase, i32, i32),
    Click(i32, i32),
    Touch(i32, i32),
    Drag(i32, i32),
    Release,
    Shift,
    Text(char),
    Erase,
}

pub struct App {
    pub touch: crate::touch::State,
    pub game: Game,
    pub journal: Journal,
    pub case: crate::cases::Session,
    pub lift: u8,
    pub audio: bool,
    pub chime: bool,
    pub theme_cursor: usize,
    pub folder: usize,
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
        let journal = active
            .and_then(|i| {
                Journal::load(&store, profiles[i].id)
                    .map_err(|_| message = Some("Journal illisible conservé."))
                    .ok()
            })
            .unwrap_or_default();
        Self {
            touch: crate::touch::State::new(&store, &mut message),
            case: Default::default(),
            journal,
            lift: 0,
            chime: false,
            theme_cursor: 0,
            folder: 0,
            audio: store.audio().unwrap_or_default().unwrap_or(false),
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
        if self.touch.repeat() {
            self.action(Action::Erase)
        }
        self.lift = self.lift.saturating_sub(1);
        if self.escort > 0 {
            self.escort -= 1;
        } else if self.page == Page::Play && self.activity.is_none() && self.panel == Panel::None {
            let movement = if movement == V::default() {
                self.drag.map_or_else(|| self.touch.direction(), |(_, v)| v)
            } else {
                movement
            };
            self.game.tick(
                movement,
                sprint || self.touch.keys[2].is_some(),
                water_visible,
            );
        }
    }

    pub(crate) fn save(&mut self) -> bool {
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
        let journal = Journal::load(&self.store, p.id);
        self.case = Default::default();
        self.folder = 0;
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
        self.journal = journal.unwrap_or_else(|_| {
            self.message = Some("Journal illisible conservé.");
            Journal::default()
        });
    }

    pub fn update_journal(&mut self, new: Journal) -> bool {
        let Some(p) = self.profile() else {
            return false;
        };
        if self.journal.save(&self.store, p.id, new).is_err() {
            self.message = Some("Journal non enregistré. Vérifie le fichier et relance.");
            return false;
        }
        self.message = None;
        self.journal = new;
        true
    }

    pub fn theme_available(&self, i: usize) -> bool {
        match i {
            0 => true,
            1 => crate::menu::progress(self).0 > 0,
            2 => self.journal.medals != 0,
            _ => false,
        }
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
                Self::navigate(&mut self.menu, n, action);
                if self.page == Page::Menu && !self.game.reduce_motion {
                    self.lift = 9;
                }
            }
            Help if self.page == Page::Menu => self.panel = Panel::Guide,
            Back | PauseKey if self.page == Page::Pause => self.page = Page::Play,
            Back => self.page = Page::Quit,
            Confirm | Space => match self.choices()[self.menu] {
                Choice::Home => {
                    self.case = Default::default();
                    self.menu = 1;
                    self.page = Page::Menu;
                }
                Choice::Cases | Choice::Shop if self.active.is_none() => self.show_profiles(),
                Choice::Shop => {
                    self.theme_cursor = self.journal.theme;
                    self.panel = Panel::Shop;
                }
                Choice::Cases => self.panel = Panel::Cases,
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
        let context = |a: &Self| {
            (
                a.page,
                a.panel,
                a.game.stay.zone,
                a.activity.as_ref().map(|t| (t.task, t.won)),
                a.save_failed,
                a.escort > 0,
            )
        };
        let before = context(self);
        match action {
            Action::Pointer(id, phase, x, y) => self.pointer(id, phase, x, y),
            Action::Release => {
                self.touch.cancel();
                self.drag = None
            }
            _ => self.apply(action),
        }
        if before != context(self) || action == Action::Fullscreen {
            self.touch.cancel();
            self.drag = None;
        }
    }

    fn apply(&mut self, action: Action) {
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
            Select | Help
                if self.panel == Panel::None
                    && self.page == Page::Play
                    && self.activity.is_none()
                    && self.game.stay.zone == Zone::Place =>
            {
                let r = crate::menu::plan::mini_rect(self.game.pos);
                Click(r.x + r.w / 2, r.y + r.h / 2)
            }
            Select
                if self
                    .activity
                    .as_ref()
                    .is_some_and(|a| a.task == crate::activities::Task::Plan) =>
            {
                Back
            }
            Select => Help,
            a => a,
        };
        // A gesture starts only on the free game surface. An interaction,
        // a transition or losing focus always releases the virtual stick.
        match action {
            Touch(x, y) => {
                let walking = self.panel == Panel::None
                    && self.page == Page::Play
                    && self.activity.is_none()
                    && self.escort == 0
                    && !self.save_failed
                    && (14..786).contains(&x)
                    && (172..444).contains(&y);
                self.action(Click(x, y));
                if walking
                    && self.page == Page::Play
                    && self.activity.is_none()
                    && self.panel == Panel::None
                {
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
            _ => self.drag = None,
        }
        if self.page != Page::Play && matches!(action, Confirm | Space | Click(..)) {
            self.chime = true;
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
            if let Click(x, y) = action {
                if let Some(i) = (0..3).find(|&i| {
                    crate::menu::recovery(i).overlaps(crate::platform::Rect::new(x, y, 1, 1))
                }) {
                    self.action([Confirm, Back, Discard][i]);
                }
                return;
            }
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
        if self.panel == Panel::Desk {
            if let Click(x, y) = action {
                crate::menu::click(self, x, y)
            } else {
                self.case_action(action);
            }
            return;
        }
        let in_case = self
            .activity
            .as_ref()
            .is_some_and(|t| self.investigating(t.task));
        if let Some(task) = &mut self.activity {
            if task.task == crate::activities::Task::Plan {
                if task.plan.handle(action, self.game.pos) {
                    self.activity = None;
                }
                return;
            }
            if in_case && task.won {
                if matches!(action, Back | Confirm | Space | PauseKey)
                    || matches!(action,Click(x,y) if [crate::activities::QUIT,crate::activities::RUN,crate::activities::RESET].iter().any(|r|r.overlaps(crate::platform::Rect::new(x,y,1,1))))
                {
                    self.activity = None;
                    self.desk();
                    let mut j = self.journal;
                    j.notes[self.folder] |= crate::cases::PROOF;
                    self.update_journal(j);
                }
                return;
            }
            let before = self.game.stay;
            match task.handle(action, &mut self.game.stay) {
                Event::StayHere => (),
                Event::Close => {
                    self.activity = None;
                    if in_case {
                        self.desk();
                    }
                }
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
            if before != self.game.stay && !self.save() {
                return;
            }
            if in_case && self.activity.as_ref().is_some_and(|t| t.won) {
                let mut j = self.journal;
                j.notes[self.folder] |= crate::cases::PROOF;
                self.update_journal(j);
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
                    if let crate::rooms::Interaction::Start(t) = door.interaction {
                        if self.investigating(t) {
                            self.desk();
                            return;
                        }
                    }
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
            Panel::Shop => match action {
                Back => {
                    self.panel = Panel::None;
                    self.message = None;
                }
                Previous | Next => {
                    Self::navigate(&mut self.theme_cursor, 3, action);
                    self.message = None;
                }
                Confirm | Space if self.theme_available(self.theme_cursor) => {
                    if self.update_journal(Journal {
                        theme: self.theme_cursor,
                        ..self.journal
                    }) {
                        self.message = Some("Fond d’écran appliqué.")
                    }
                }
                Confirm | Space => {
                    self.message = Some("Termine le défi indiqué pour débloquer ce fond.")
                }
                _ => (),
            },
            Panel::Desk => unreachable!(),
            Panel::Cases => match action {
                Confirm | Space => {
                    self.panel = Panel::Desk;
                    self.case = Default::default();
                    self.case.cursor = usize::from(self.journal.expert & (1 << self.folder) != 0);
                }
                Back => self.panel = Panel::None,
                Previous | Next => Self::navigate(&mut self.folder, 4, action),
                _ => (),
            },
            Panel::Badges => {
                if matches!(action, Next | Previous | Help | Confirm | Back | Space) {
                    self.panel = Panel::Guide
                }
            }
            Panel::Manual => {
                if matches!(action, Help | Confirm | Back | Space) {
                    self.panel = Panel::Controls
                }
            }
            Panel::Controls => match action {
                Previous | Next => Self::navigate(&mut self.touch.cursor, 5, action),
                Help => self.panel = Panel::Manual,
                Back => {
                    self.panel = Panel::Settings;
                    self.message = None
                }
                Confirm | Space if self.touch.cursor == 4 => self.panel = Panel::Manual,
                Confirm | Space => {
                    self.message = self
                        .touch
                        .adjust(&self.store, self.touch.cursor)
                        .err()
                        .map(|_| "Réglage non enregistré. Fichier tactile conservé.");
                }
                _ => (),
            },
            Panel::Guide if matches!(action, Next | Previous) => self.panel = Panel::Badges,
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
                Help => {
                    self.touch.cursor = 0;
                    self.message = None;
                    self.panel = Panel::Controls
                }
                Confirm | Space | Previous | Next if self.setting == 3 => self.panel = Panel::Test,
                Vertical(down) => self.setting = (self.setting + if down { 1 } else { 5 }) % 6,
                Confirm | Space | Previous | Next if self.setting == 4 => {
                    if self.store.set_audio(!self.audio).is_ok() {
                        self.audio = !self.audio;
                        self.chime = true;
                        self.message = None;
                    } else {
                        self.message = Some("Réglage audio illisible ou non enregistré.")
                    }
                }
                Confirm | Space if self.setting == 5 => {
                    self.message = Some(match self.profile() {
                        None => "Choisis d’abord un profil.",
                        Some(p) if self.store.snapshot(p).is_ok() => {
                            "Copie du profil et du journal créée dans les sauvegardes."
                        }
                        _ => "Copie impossible. Vérifie le dossier de sauvegarde.",
                    })
                }
                Previous | Next if self.setting == 5 => (),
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
