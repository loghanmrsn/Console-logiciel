//! 800 × 480 Brume UI. Reuse Godot's baked glyphs and scalable panel corners.
use crate::app::{App, Choice, Page, Panel, MENU};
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

    fn buttons(&self, app: &App) {
        let step = 768 / MENU.len() as i32;
        for (i, choice) in MENU.iter().enumerate() {
            let title = match choice {
                Choice::Play if app.page == Page::Pause => "Reprendre",
                Choice::Play => "Commencer",
                Choice::Profiles => "Profils",
                Choice::Settings => "Paramètres",
                Choice::Quit => "Quitter",
            };
            let x = 16 + i as i32 * step;
            let selected = app.menu == i;
            self.panel(
                if selected { PRIMARY } else { BUTTON },
                Rect::new(x + 6, 380, step - 12, 50),
            );
            self.center(
                x + step / 2,
                405,
                NORMAL,
                if selected { [255; 3] } else { INK },
                title,
            );
        }
        if let Some(message) = app.message {
            self.panel(WARNING, Rect::new(80, 314, 640, 40));
            self.center(400, 334, SMALL, RED, message);
        }
    }

    fn settings(&self, reduced: bool) {
        self.panel(CARD, Rect::new(114, 112, 572, 264));
        self.text(145, 150, TITLE, INK, "Paramètres");
        self.text(
            145,
            188,
            SMALL,
            MUTED,
            "Ce réglage est commun à tous les profils.",
        );
        self.panel(FOCUS, Rect::new(144, 216, 512, 60));
        self.text(164, 246, NORMAL, INK, "Réduire les animations");
        self.center(
            591,
            246,
            NORMAL,
            BLUE,
            if reduced {
                "←  Oui  →"
            } else {
                "←  Non  →"
            },
        );
        self.text(
            145,
            310,
            SMALL,
            INK,
            "Avec « Oui », l’eau et Caramiel au repos restent immobiles.",
        );
        self.text(
            145,
            339,
            SMALL,
            MUTED,
            "La marche et le sprint restent animés.",
        );
        self.footer("← →  Modifier et enregistrer          Échap  Retour");
    }

    fn profiles(&self, app: &App) {
        let count = app.profiles.len();
        let offset = match count {
            1 => 56,
            2 => 28,
            _ => 0,
        };
        self.panel(CARD, Rect::new(114, 66 + offset, 572, 356 - 2 * offset));
        self.text(142, 99 + offset, TITLE, INK, "Profils");
        if count > 3 && app.cursor < count {
            self.center(
                621,
                99,
                SMALL,
                MUTED,
                &format!("{} / {}", app.cursor + 1, count),
            );
        }
        let status = if app.damaged > 0 {
            "Profils illisibles conservés et exclus de la liste."
        } else if count == 0 {
            "Crée ton premier profil pour rejoindre Caramiel."
        } else {
            "Chaque profil retrouve sa position sur la place."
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
        if let Some(p) = app.profile() {
            self.screen.fill(Rect::new(60, 0, 500, 54), BG);
            self.text(64, 27, NORMAL, INK, &p.name);
        }
        if app.page == Page::Play {
            return;
        }
        if app.panel == Panel::None && !app.save_failed {
            self.buttons(app);
            return;
        }
        self.screen
            .fill(Rect::new(14, 54, 772, 390), [30, 48, 64, 108]);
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
        match app.panel {
            Panel::Settings => self.settings(app.game.reduce_motion),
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
