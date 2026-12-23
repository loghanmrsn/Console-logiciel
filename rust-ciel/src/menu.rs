//! 800 × 480 Brume UI. Reuse Godot's baked glyphs and scalable panel corners.
use crate::app::{Action, App, Choice, Page, Panel};
use crate::platform::{Rect, Screen, Texture};
mod city;
mod devices;
mod workshop;
use crate::activities::{Activity, Task};
use crate::rooms::Zone;
use crate::storage::MAX_NAME;

type Color = [u8; 3];
const INK: Color = [36, 50, 64];
const MUTED: Color = [80, 99, 116];
const BLUE: Color = [47, 94, 132];
const RED: Color = [146, 55, 37];
const SMALL: i32 = 0;
const NORMAL: i32 = 1;
const TITLE: i32 = 2;
const CARD: i32 = 0;
const BUTTON: i32 = 1;
const PRIMARY: i32 = 2;
const FOCUS: i32 = 3;
const WARNING: i32 = 4;
const BG: [u8; 4] = [243, 245, 247, 255];

pub struct Menu<'a> {
    screen: &'a Screen,
    atlas: Texture,
    parts: Texture,
    widths: Vec<i32>,
}

impl<'a> Menu<'a> {
    pub fn load(screen: &'a Screen) -> Result<Self, String> {
        let atlas = screen.texture(include_bytes!("../assets/menu.png"), false)?;
        let widths = include_str!("../assets/advances.txt")
            .split_whitespace()
            .map(|n| n.parse().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(widths.len(), 264 * 3);
        Ok(Self {
            screen,
            atlas,
            parts: screen.texture(include_bytes!("../assets/ateliers/tour.png"), false)?,
            widths,
        })
    }

    fn glyph(c: char) -> i32 {
        if (c as u32) < 256 {
            return c as i32;
        }
        "ŒœŸ’←→↑↓"
            .chars()
            .position(|k| c == k)
            .map_or(63, |i| 256 + i as i32)
    }

    fn width(&self, size: i32, text: &str) -> i32 {
        text.chars()
            .map(|c| self.widths[(size * 264 + Self::glyph(c)) as usize])
            .sum()
    }

    fn text(&self, mut x: i32, y: i32, size: i32, color: Color, text: &str) {
        self.atlas.tint(color);
        for c in text.chars() {
            let i = Self::glyph(c);
            let width = self.widths[(size * 264 + i) as usize];
            if c != ' ' {
                let src = Rect::new((i % 32) * 36, (i / 32 + size * 9) * 36, 36, 36);
                self.screen.draw(&self.atlas, src, src.moved(x - 4, y - 18));
            }
            x += width;
        }
    }

    fn center(&self, x: i32, y: i32, size: i32, color: Color, text: &str) {
        self.text(x - self.width(size, text) / 2, y, size, color, text);
    }

    fn panel(&self, style: i32, r: Rect) {
        self.atlas.tint([255; 3]);
        // Nine-slice, with 8 px outside the requested bounds for the shadow.
        let axis = |p: i32, w: i32| {
            [
                (0, 26, p - 8, 26),
                (26, 20, p + 18, w - 36),
                (46, 26, p + w - 18, 26),
            ]
        };
        for (u, sw, x, w) in axis(r.x, r.w) {
            for (v, sh, y, h) in axis(r.y, r.h) {
                self.screen.draw(
                    &self.atlas,
                    Rect::new(style * 72 + u, 972 + v, sw, sh),
                    Rect::new(x, y, w, h),
                );
            }
        }
    }

    fn footer(&self, text: &str) {
        self.screen.fill(Rect::new(0, 440, 800, 40), BG);
        self.center(400, 460, SMALL, MUTED, text);
    }

    fn launcher(&self, app: &App) {
        let profile = app.profile();
        let name = profile.map_or("Aucun profil actif".into(), |p| {
            format!("Profil   ·   {}", p.name)
        });
        let w = self.width(NORMAL, &name);
        self.screen.fill(
            Rect::new(749 - w, 25, 10, 10),
            if profile.is_some() {
                [39, 138, 117, 255]
            } else {
                [150, 168, 181, 255]
            },
        );
        self.text(774 - w, 30, NORMAL, INK, &name);
        self.panel(FOCUS, Rect::new(20, 62, 760, 273));
        self.text(46, 102, TITLE, INK, "Caramiel");
        let (place, label) = match profile {
            Some(p) => (p.stay.zone.map().name, "Reprendre"),
            None if app.profiles.is_empty() => ("Commence ton aventure", "Créer un profil"),
            None => ("Retrouve ta partie", "Choisir un profil"),
        };
        self.text(46, 136, NORMAL, MUTED, place);
        let (done, total) = progress(app);
        self.text(46, 185, SMALL, BLUE, "ATELIERS VALIDÉS");
        let score = format!("{done} / {total}");
        self.text(370 - self.width(NORMAL, &score), 185, NORMAL, INK, &score);
        for i in 0..total {
            let x = 46 + i * 328 / total;
            let end = 46 + (i + 1) * 328 / total;
            self.screen.fill(
                Rect::new(x, 207, end - x - 4, 10),
                if i < done {
                    [31, 130, 113, 255]
                } else {
                    [192, 212, 226, 255]
                },
            );
        }
        self.panel(PRIMARY, PLAY);
        self.center(208, 278, TITLE, [255; 3], label);
        self.panel(CARD, Rect::new(408, 78, 354, 166));
        self.panel(BUTTON, HELP);
        self.center(585, 284, NORMAL, BLUE, "Où sont les ateliers ?   ·   F1");
    }

    fn guide(&self, app: &App) {
        self.panel(CARD, Rect::new(30, 68, 740, 353));
        self.text(55, 103, TITLE, INK, "Depuis la fontaine");
        let p = app.profile().map_or(0, |p| p.stay.progress);
        for (i, (direction, place, detail, bits)) in [
            (
                "←  Ouest",
                "Boutiques CIEL",
                "Sous le bâtiment A, de gauche à droite : informatique, serveurs, réseau.",
                0x403fu16,
            ),
            (
                "↑  Nord",
                "Lycée Louise Michel",
                "À l’accueil, suis la surveillante. L’atelier 1 mène au labo City CIEL.",
                0x1c0,
            ),
            (
                "↑ →  Nord-est",
                "Studio web",
                "Au nord du CTF, rejoins Nora pour corriger un titre et un lien.",
                0x3000,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 152 + i as i32 * 91;
            self.screen
                .fill(Rect::new(55, y - 24, 690, 2), [222, 232, 239, 255]);
            self.text(55, y, SMALL, BLUE, direction);
            self.text(217, y, NORMAL, INK, place);
            self.center(
                698,
                y,
                NORMAL,
                BLUE,
                &format!("{} / {}", (p & bits).count_ones(), bits.count_ones()),
            );
            self.text(55, y + 34, SMALL, MUTED, detail);
        }
        self.footer("En ville, touche Plan pour te repérer.   ·   Échap ou Retour pour fermer");
    }

    fn buttons(&self, app: &App) {
        for (i, choice) in app.choices().iter().enumerate() {
            let title = match choice {
                Choice::Play if app.page == Page::Pause => "Reprendre",
                Choice::Play => "Jeux",
                Choice::Home => "Accueil",
                Choice::Profiles => "Profils",
                Choice::Settings => "Paramètres",
                Choice::Quit => "Quitter",
            };
            let r = nav(i);
            let selected = app.menu == i;
            self.panel(if selected { PRIMARY } else { BUTTON }, r);
            self.center(
                r.x + r.w / 2,
                r.y + 25,
                NORMAL,
                if selected { [255; 3] } else { INK },
                title,
            );
        }
        self.footer(
            "Croix  Choisir    ·    A  Valider    ·    Y  Aide    ·    F11  Écran    ·    B  Retour",
        );
        if let Some(message) = app.message {
            self.panel(WARNING, Rect::new(56, 332, 688, 40));
            self.center(400, 352, SMALL, RED, message);
        }
    }

    fn settings(&self, app: &App) {
        self.text(42, 87, TITLE, INK, "Paramètres");
        self.text(313, 88, SMALL, MUTED, "Réglages communs à tous les profils");
        for (i, (label, value, detail)) in [
            (
                "Réduire les animations",
                if app.game.reduce_motion { "Oui" } else { "Non" },
                "Fige les jets et le chat au repos.",
            ),
            (
                "Affichage",
                if app.fullscreen {
                    "Plein écran"
                } else {
                    "Fenêtré"
                },
                "F11 bascule aussi pendant la partie.",
            ),
            (
                "Performance",
                if app.performance { "Oui" } else { "Non" },
                "Jets animés à 6 au lieu de 12 images/s.",
            ),
        ]
        .iter()
        .enumerate()
        {
            let r = setting(i);
            let focus = app.setting == i;
            self.panel(if focus { FOCUS } else { BUTTON }, r);
            if focus {
                self.screen
                    .fill(Rect::new(r.x + 12, r.y + 15, 5, 46), [41, 122, 135, 255]);
            }
            self.text(r.x + 26, r.y + 23, NORMAL, INK, label);
            self.text(
                r.x + r.w - 22 - self.width(NORMAL, value),
                r.y + 23,
                NORMAL,
                BLUE,
                value,
            );
            self.text(r.x + 26, r.y + 54, SMALL, MUTED, detail);
        }
        let test = setting(3);
        self.panel(if app.setting == 3 { PRIMARY } else { BUTTON }, test);
        self.center(
            400,
            test.y + 24,
            NORMAL,
            if app.setting == 3 { [255; 3] } else { BLUE },
            "Tester les commandes    ·    Select",
        );
        for (i, (label, description)) in [
            (
                "Marcher",
                "ZQSD, flèches ou glisser   ·   Maj ou L/R pour sprinter",
            ),
            (
                "Agir et pause",
                "Espace, A ou toucher   ·   Échap, P ou Start pour la pause",
            ),
            (
                "AZERTY",
                "Toucher ou croix + A   ·   Y Maj   ·   X effacer   ·   Select valider",
            ),
        ]
        .iter()
        .enumerate()
        {
            let y = 360 + i as i32 * 30;
            self.text(43, y, SMALL, BLUE, label);
            self.text(209, y, SMALL, INK, description);
        }
        self.footer(
            "↑ ↓  Choisir      ·      Entrée  Modifier et enregistrer      ·      Échap  Retour",
        );
    }

    fn profiles(&self, app: &App) {
        let count = app.profiles.len();
        let offset = profile_offset(count);
        self.panel(CARD, Rect::new(114, 66 + offset, 572, 356 - 2 * offset));
        self.text(142, 99 + offset, TITLE, INK, "Profils");
        if count > 3 {
            for (i, title) in ["↑", "↓"].iter().enumerate() {
                let r = scroll(i);
                self.panel(BUTTON, r);
                self.center(r.x + 24, r.y + 19, NORMAL, BLUE, title);
            }
            self.center(
                482,
                99,
                SMALL,
                MUTED,
                &format!("{} / {}", (app.cursor + 1).min(count), count),
            );
        }
        let status = if app.damaged > 0 {
            "Profils illisibles conservés et exclus de la liste."
        } else if count == 0 {
            "Crée ton premier profil pour rejoindre Caramiel."
        } else {
            "Chaque profil retrouve sa dernière position."
        };
        self.text(
            142,
            133 + offset,
            SMALL,
            if app.damaged > 0 { RED } else { MUTED },
            status,
        );
        let first = app.cursor.saturating_sub(2).min(count.saturating_sub(3));
        for (i, p) in app.profiles.iter().enumerate().skip(first).take(3) {
            let y = 160 + offset + ((i - first) as i32) * 56;
            let focus = app.cursor == i;
            self.panel(
                if focus { FOCUS } else { BUTTON },
                Rect::new(142, y, 516, 46),
            );
            self.text(161, y + 23, NORMAL, INK, &p.name);
            self.text(
                490,
                y + 23,
                SMALL,
                BLUE,
                &format!("{} / 13", (p.stay.progress & 0xf1ff).count_ones()),
            );
            if Some(p.id) == app.profile().map(|p| p.id) {
                self.text(590, y + 23, SMALL, BLUE, "Actif");
            }
        }
        if count == 0 {
            self.center(400, 224, TITLE, BLUE, "Aucun profil");
            self.center(
                400,
                264,
                NORMAL,
                MUTED,
                "Tes sauvegardes resteront sur cet appareil.",
            );
        }
        let selected = app.cursor == count;
        self.panel(
            if selected { PRIMARY } else { BUTTON },
            Rect::new(142, 344 - offset, 516, 51),
        );
        self.center(
            400,
            370 - offset,
            NORMAL,
            if selected { [255; 3] } else { INK },
            "+  Créer un profil",
        );
        self.footer("↑ ↓  Choisir          Entrée  Valider          Échap  Retour");
    }

    fn create(&self, app: &App, launch: bool) {
        self.text(22, 30, TITLE, BLUE, "Créer un profil");
        self.panel(BUTTON, BACK);
        self.center(722, 28, NORMAL, INK, "←  Retour");
        self.panel(FOCUS, Rect::new(18, 60, 764, 54));
        let count = app.input.chars().count();
        let name = if count == 0 { "Ton pseudo" } else { &app.input };
        self.text(37, 87, TITLE, if count == 0 { MUTED } else { INK }, name);
        if count > 0 && count < MAX_NAME {
            self.screen.fill(
                Rect::new(40 + self.width(TITLE, name), 74, 2, 26),
                [56, 107, 149, 255],
            );
        }
        self.center(725, 87, NORMAL, BLUE, &format!("{count} / {MAX_NAME}"));
        let hint = if app.shift {
            "Maj active pour la prochaine lettre."
        } else if launch {
            "Valider crée ton profil et lance Caramiel."
        } else {
            "Valider crée ton profil et le sélectionne."
        };
        self.text(
            24,
            132,
            SMALL,
            if app.message.is_some() { RED } else { MUTED },
            app.message.unwrap_or(hint),
        );
        self.screen
            .fill(Rect::new(0, 150, 800, 330), [221, 231, 241, 255]);
        let (row, col) = app.key_focus.unwrap_or((1, 0));
        let index = (0..row).map(key_count).sum::<usize>() + col;
        for (i, (r, c)) in characters(app.shift).enumerate() {
            self.panel(if i == index { FOCUS } else { BUTTON }, r);
            self.center(
                r.x + r.w / 2,
                r.y + r.h / 2,
                TITLE,
                INK,
                c.encode_utf8(&mut [0; 4]),
            );
        }
        for (i, (r, label, action)) in CONTROLS.into_iter().enumerate() {
            let active = action == Action::Confirm || (action == Action::Shift && app.shift);
            self.panel(
                if active {
                    PRIMARY
                } else if row == 5 && col == i {
                    FOCUS
                } else {
                    BUTTON
                },
                r,
            );
            self.center(
                r.x + r.w / 2,
                r.y + r.h / 2,
                NORMAL,
                if active { [255; 3] } else { BLUE },
                label,
            );
        }
    }

    pub fn draw(&self, app: &App) {
        if app.escort > 0 {
            self.center(
                400,
                28,
                TITLE,
                BLUE,
                "Louise Michel   ·   Vers les ateliers",
            );
            self.footer("Avec la surveillante     ·     Espace ou toucher pour passer");
            return;
        }
        if let Some(task) = &app.activity {
            self.activity(task, app);
            return;
        }
        if let Panel::Create { launch } = app.panel {
            self.create(app, launch);
            return;
        }
        let overlay = app.panel != Panel::None || app.save_failed;
        if app.page == Page::Menu || overlay {
            self.text(26, 30, TITLE, BLUE, "Console CIEL");
            if !overlay {
                self.launcher(app);
            }
        } else if let Some(p) = app.profile() {
            self.screen.fill(Rect::new(60, 0, 500, 54), BG);
            self.text(64, 27, NORMAL, INK, &p.name);
        }
        if app.page == Page::Play {
            self.hud(app);
            return;
        }
        if !overlay {
            self.buttons(app);
            return;
        }
        self.screen
            .fill(Rect::new(14, 54, 772, 390), [225, 233, 241, 255]);
        if app.save_failed {
            self.panel(CARD, Rect::new(84, 127, 632, 226));
            self.center(400, 172, TITLE, RED, "Échec de la sauvegarde");
            self.center(
                400,
                219,
                NORMAL,
                INK,
                "Ta position actuelle reste en mémoire.",
            );
            self.center(
                400,
                255,
                SMALL,
                MUTED,
                "Vérifie le fichier, les droits et l’espace disponible.",
            );
            self.center(
                400,
                304,
                NORMAL,
                BLUE,
                "Entrée  Réessayer       Échap  Reprendre",
            );
            self.footer("F10  Quitter sans enregistrer la dernière position");
            return;
        }
        self.panel(BUTTON, BACK);
        self.center(722, 28, SMALL, INK, "←  Retour");
        match app.panel {
            Panel::Guide => self.guide(app),
            Panel::Settings => self.settings(app),
            Panel::Test => self.devices(app),
            Panel::Profiles => self.profiles(app),
            Panel::Create { .. } | Panel::None => {}
        }
        if let Some(msg) = app.message {
            self.screen.fill(Rect::new(0, 439, 800, 41), BG);
            self.center(400, 460, SMALL, RED, msg);
        }
    }
}

// A single geometry for drawing and hit testing, in SDL logical pixels.
const ROWS: [&str; 5] = [
    "1234567890",
    "azertyuiop",
    "qsdfghjklm",
    "wxcvbn-_.'",
    "àâæçéèêëîïôœùûüÿ",
];
const CONTROLS: [(Rect, &str, Action); 4] = [
    (Rect::new(18, 416, 132, 52), "↑  Maj", Action::Shift),
    (Rect::new(158, 416, 272, 52), "Espace", Action::Text(' ')),
    (Rect::new(438, 416, 154, 52), "Effacer", Action::Erase),
    (Rect::new(600, 416, 182, 52), "Valider", Action::Confirm),
];

pub(crate) fn key_count(r: usize) -> usize {
    ROWS.get(r)
        .map_or(CONTROLS.len(), |row| row.chars().count())
}
pub(crate) fn key_action(r: usize, c: usize, shift: bool) -> Action {
    if r == ROWS.len() {
        return CONTROLS[c].2;
    }
    let index = (0..r).map(key_count).sum::<usize>() + c;
    Action::Text(characters(shift).nth(index).unwrap().1)
}

fn characters(shift: bool) -> impl Iterator<Item = (Rect, char)> {
    ROWS.iter().enumerate().flat_map(move |(row, letters)| {
        let n = letters.chars().count() as i32;
        letters.chars().enumerate().map(move |(col, c)| {
            let col = col as i32;
            let x = 768 * col / n;
            let width = 768 * (col + 1) / n - x - 4;
            let r = Rect::new(18 + x, 156 + row as i32 * 52, width, 46);
            let c = if shift {
                c.to_uppercase().next().unwrap_or(c)
            } else {
                c
            };
            (r, c)
        })
    })
}

// Seven shop stations, three lab stations and two web exercises. The three
// wiring bits track a door mechanism, not additional completed workshops.
pub(crate) fn progress(app: &App) -> (i32, i32) {
    let bits = app.profile().map_or(0, |p| p.stay.progress);
    ((bits & 0x71ff).count_ones() as i32, 12)
}
const PLAY: Rect = Rect::new(46, 245, 324, 66);
const HELP: Rect = Rect::new(408, 256, 354, 56);
// Keep the northern doors and the character visible. Clicks and rendering
// use the same transform even on a letterboxed touchscreen.
fn hud_rect(app: &App, r: Rect) -> Rect {
    if app.game.stay.zone != Zone::Place && app.game.pos.1 < 235. {
        r.moved(r.x, r.y + 307)
    } else {
        r
    }
}
const PLAN: Rect = Rect::new(658, 120, 116, 43);
const INTERACT: Rect = Rect::new(226, 66, 348, 50);
const PAUSE: Rect = Rect::new(658, 68, 116, 42);
const BACK: Rect = Rect::new(660, 6, 124, 44);
fn nav(i: usize) -> Rect {
    Rect::new(18 + i as i32 * 154, 380, 148, 50)
}
fn setting(i: usize) -> Rect {
    match i {
        0 => Rect::new(36, 118, 356, 80),
        1 => Rect::new(36, 208, 728, 80),
        3 => Rect::new(36, 295, 728, 48),
        _ => Rect::new(406, 118, 358, 80),
    }
}
fn scroll(i: usize) -> Rect {
    Rect::new(550 + 60 * i as i32, 80, 48, 38)
}
fn profile_offset(count: usize) -> i32 {
    match count {
        1 => 56,
        2 => 28,
        _ => 0,
    }
}

// Mouse targets and keyboard actions share a single state machine.
pub fn click(app: &mut App, x: i32, y: i32) {
    let hit = |r: Rect| r.overlaps(Rect::new(x, y, 1, 1));
    if app.panel != Panel::None && hit(BACK) {
        app.action(Action::Back);
        return;
    }
    match app.panel {
        Panel::None if app.page == Page::Play => {
            if hit(hud_rect(app, INTERACT)) && app.game.nearby().is_some() {
                app.action(Action::Space);
            } else if hit(PLAN) && app.game.stay.zone == Zone::Place {
                app.game.stop();
                app.activity = Some(Activity::new(
                    Task::Plan,
                    "Plan de la ville",
                    app.game.stay.progress,
                ));
            } else if hit(hud_rect(app, PAUSE)) {
                app.action(Action::PauseKey);
            }
        }
        Panel::Guide => {}
        Panel::Test => app.feedback = "Contact tactile ou clic reçu.",
        Panel::None if app.page == Page::Menu && hit(HELP) => app.action(Action::Help),
        Panel::None => {
            let selected = if app.page == Page::Menu && hit(PLAY) {
                Some(1)
            } else {
                (0..app.choices().len()).find(|&i| hit(nav(i)))
            };
            if let Some(i) = selected {
                app.menu = i;
                app.action(Action::Confirm);
            }
        }
        Panel::Settings => {
            for i in 0..4 {
                if hit(setting(i)) {
                    app.setting = i;
                    app.action(Action::Confirm);
                    break;
                }
            }
        }
        Panel::Create { .. } => {
            if let Some((_, _, key)) = CONTROLS.iter().find(|(r, _, _)| hit(*r)) {
                app.action(*key);
            } else if let Some((_, c)) = characters(app.shift).find(|(r, _)| hit(*r)) {
                app.action(Action::Text(c));
            }
        }
        Panel::Profiles => {
            let count = app.profiles.len();
            if count > 3 && (hit(scroll(0)) || hit(scroll(1))) {
                app.action(if hit(scroll(0)) {
                    Action::Previous
                } else {
                    Action::Next
                });
                return;
            }
            let offset = profile_offset(count);
            let first = app.cursor.saturating_sub(2).min(count.saturating_sub(3));
            let sel = if hit(Rect::new(142, 344 - offset, 516, 51)) {
                Some(count)
            } else {
                (first..count).take(3).find(|i| {
                    hit(Rect::new(
                        142,
                        160 + offset + (*i - first) as i32 * 56,
                        516,
                        46,
                    ))
                })
            };
            if let Some(i) = sel {
                app.cursor = i;
                app.action(Action::Confirm);
            }
        }
    }
}
