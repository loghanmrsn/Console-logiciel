//! 800 × 480 Brume UI. Reuse Godot's baked glyphs and scalable panel corners.
use crate::app::{Action, App, Choice, Page, Panel};
use crate::platform::{Rect, Screen, Texture};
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
        let name = app.profile().map_or("Aucun profil", |p| p.name.as_str());
        self.text(774 - self.width(NORMAL, name), 30, NORMAL, INK, name);
        self.panel(FOCUS, Rect::new(20, 70, 760, 262));
        self.text(48, 111, SMALL, BLUE, "ACCUEIL    /    JEUX");
        self.text(48, 149, TITLE, INK, "Caramiel");
        self.text(48, 185, NORMAL, INK, "Explore la place des Tilleuls.");
        self.text(48, 215, SMALL, MUTED, "Retrouve ta partie en choisissant");
        self.text(48, 237, SMALL, MUTED, "ton profil sur cette console.");
        self.panel(PRIMARY, PLAY);
        self.center(
            154,
            285,
            NORMAL,
            [255; 3],
            if app.profile().is_some() {
                "Jouer"
            } else if app.profiles.is_empty() {
                "Créer et jouer"
            } else {
                "Choisir un profil"
            },
        );
        self.panel(CARD, Rect::new(410, 99, 352, 204));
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
        self.footer("← →  Choisir          Entrée  Valider          F11  Plein écran");
        if let Some(message) = app.message {
            self.panel(WARNING, Rect::new(56, 332, 688, 40));
            self.center(400, 352, SMALL, RED, message);
        }
    }

    fn settings(&self, app: &App) {
        self.panel(CARD, Rect::new(114, 98, 572, 287));
        self.text(145, 135, TITLE, INK, "Paramètres");
        self.text(
            145,
            166,
            SMALL,
            MUTED,
            "Ces réglages sont communs à tous les profils.",
        );
        let motion = if app.game.reduce_motion { "Oui" } else { "Non" };
        let display = if app.fullscreen {
            "Plein écran sans bordure"
        } else {
            "Fenêtré"
        };
        for (i, (label, value)) in [("Réduire les animations", motion), ("Affichage", display)]
            .iter()
            .enumerate()
        {
            let r = setting(i);
            self.panel(
                if app.display_row == (i == 1) {
                    FOCUS
                } else {
                    BUTTON
                },
                r,
            );
            self.text(164, r.y + 28, NORMAL, INK, label);
            self.text(
                634 - self.width(NORMAL, value),
                r.y + 28,
                NORMAL,
                BLUE,
                value,
            );
        }
        self.text(
            145,
            347,
            SMALL,
            MUTED,
            "F11 bascule l’affichage, même en jeu.",
        );
        self.footer("↑ ↓  Choisir          ← →  Modifier et enregistrer          Échap  Retour");
    }

    fn hud(&self) {
        self.panel(BUTTON, PAUSE);
        self.center(716, 89, SMALL, INK, "Pause · P");
        self.footer("Flèches ou ZQSD  Marcher      Maj  Sprint      Échap  Pause      F11  Écran");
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
        self.panel(CARD, Rect::new(114, 95, 572, 288));
        self.text(145, 135, TITLE, INK, "Créer un profil");
        self.text(145, 179, NORMAL, MUTED, "Pseudo");
        self.text(
            577,
            179,
            SMALL,
            MUTED,
            &format!("{} / {MAX_NAME}", app.input.chars().count()),
        );
        self.panel(FOCUS, Rect::new(144, 201, 512, 56));
        if app.input.is_empty() {
            self.text(165, 229, NORMAL, MUTED, "Tape ton pseudo");
        } else {
            self.text(165, 229, NORMAL, INK, &app.input);
        }
        self.screen.fill(
            Rect::new(162 + self.width(NORMAL, &app.input), 217, 2, 24),
            [56, 107, 149, 255],
        );
        self.text(
            145,
            281,
            SMALL,
            MUTED,
            "Lettres, chiffres, espaces, points, tirets et apostrophes.",
        );
        self.panel(PRIMARY, Rect::new(144, 311, 512, 48));
        self.center(
            400,
            335,
            NORMAL,
            [255; 3],
            if launch {
                "Entrée   Créer et jouer"
            } else {
                "Entrée   Créer et sélectionner"
            },
        );
        self.footer("Retour arrière  Effacer          Échap  Annuler");
    }

    pub fn draw(&self, app: &App) {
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
            self.hud();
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
            Panel::Settings => self.settings(app),
            Panel::Profiles => self.profiles(app),
            Panel::Create { launch } => self.create(app, launch),
            Panel::None => {}
        }
        if let Some(msg) = app.message {
            self.screen.fill(Rect::new(0, 439, 800, 41), BG);
            self.center(400, 460, SMALL, RED, msg);
        }
    }
}

const PLAY: Rect = Rect::new(48, 261, 212, 48);
const PAUSE: Rect = Rect::new(658, 68, 116, 42);
const BACK: Rect = Rect::new(666, 8, 112, 40);
fn nav(i: usize) -> Rect {
    Rect::new(18 + i as i32 * 154, 380, 148, 50)
}
fn setting(i: usize) -> Rect {
    Rect::new(144, 188 + i as i32 * 70, 512, 56)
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
            if hit(PAUSE) {
                app.action(Action::PauseKey);
            }
        }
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
            for i in 0..2 {
                if hit(setting(i)) {
                    app.display_row = i == 1;
                    app.action(Action::Confirm);
                    break;
                }
            }
        }
        Panel::Create { .. } => {
            if hit(Rect::new(144, 311, 512, 48)) {
                app.action(Action::Confirm);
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
