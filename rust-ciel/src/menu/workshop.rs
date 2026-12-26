use super::*;
use crate::{
    bench::{Bench, Gesture::*, Part::*},
    editor::*,
};
const DARK: [u8; 4] = [27, 48, 66, 255];
const MINT: Color = [103, 238, 183];
impl Menu<'_> {
    fn outline(&self, r: Rect) {
        for line in [
            Rect::new(r.x, r.y, r.w, 3),
            Rect::new(r.x, r.y + r.h - 3, r.w, 3),
            Rect::new(r.x, r.y, 3, r.h),
            Rect::new(r.x + r.w - 3, r.y, 3, r.h),
        ] {
            self.screen.fill(line, [255, 210, 87, 255]);
        }
    }
    fn hint(&self, d: &Activity, text: &str) {
        self.center(
            400,
            89,
            SMALL,
            if d.error { RED } else { BLUE },
            if d.error { d.message } else { text },
        );
    }
    pub(super) fn tower(&self, d: &Activity, b: &Bench) {
        let s = self.screen;
        if d.won {
            s.fill(Rect::new(28, 92, 744, 171), DARK);
            self.text(
                52,
                123,
                SMALL,
                MINT,
                "CIEL / 04     ·     DIAGNOSTIC DE DÉMARRAGE",
            );
            self.text(
                52,
                170,
                TITLE,
                [255; 3],
                if b.ssd {
                    "Stockage détecté     1 To"
                } else {
                    "Mémoire détectée     16 Go"
                },
            );
            self.text(
                52,
                214,
                NORMAL,
                MINT,
                if b.ssd {
                    "SSD 01    1 To     ·     Système restauré et démarré"
                } else {
                    "A2    8 Go       B2    8 Go       ·       Démarrage réussi"
                },
            );
            self.paragraph(d.description(), 297, NORMAL, INK);
            return;
        }
        self.hint(d, b.hint());
        let draw = |src: Rect, x, y| s.draw(&self.parts, src, src.moved(x, y));
        draw(Rect::new(0, 0, 800, 312), 0, 100);
        let piece = |new| match (b.ssd, new) {
            (true, true) => Rect::new(700, 609, 182, 40),
            (true, false) => Rect::new(493, 609, 182, 40),
            (false, true) => Rect::new(700, 493, 196, 34),
            (false, false) => Rect::new(490, 493, 196, 34),
        };
        if !b.open {
            draw(Rect::new(2, 324, 456, 284), 59, 114);
            draw(Rect::new(452, 235, 52, 48), 452, 335);
        } else {
            for i in 0..2 {
                let y = 177 + 84 * i;
                let slot = b.slots[i as usize];
                if b.ssd {
                    draw(Rect::new(490, 493, 196, 34), 252, y);
                } else if slot.part != Empty {
                    draw(
                        piece(slot.part == New),
                        252,
                        y - if slot.part == New && !slot.seated() {
                            6
                        } else {
                            0
                        },
                    );
                }
                for j in 0..2 {
                    draw(
                        Rect::new(if b.ssd || slot.closed[j] { 495 } else { 551 }, 548, 39, 38),
                        206 + j as i32 * 247,
                        y - 2,
                    );
                }
            }
            if b.ssd && b.slots[0].part != Empty {
                draw(piece(b.slots[0].part == New), 124, 337);
                if b.slots[0].part == New {
                    let locked = b.slots[0].seated();
                    let r = Lock.hit();
                    s.fill(
                        r,
                        if locked {
                            [40, 126, 97, 255]
                        } else {
                            [172, 77, 20, 255]
                        },
                    );
                    self.center(
                        379,
                        357,
                        NORMAL,
                        [255; 3],
                        if locked { "Fixé" } else { "Visser" },
                    );
                }
                if b.checked {
                    self.outline(Drive.hit());
                }
            }
            let r = Inspect.hit();
            self.panel(PRIMARY, r);
            self.center(
                641,
                444,
                NORMAL,
                [255; 3],
                if b.checked {
                    "Remettre le panneau"
                } else if b.ssd {
                    "Contrôler la fixation"
                } else {
                    "Vérifier les loquets"
                },
            );
        }
        draw(
            Rect::new(611, 540, 88, 42),
            if b.plugged { 6 } else { -51 },
            336,
        );
        if !b.plugged {
            draw(Rect::new(59, 235, 47, 45), 59, 335);
        }
        for i in 0..b.mat {
            draw(piece(false), 560, 129 + i as i32 * 54);
        }
        if b.mat == 0 {
            self.center(659, 175, NORMAL, [231, 252, 238], "Tapis antistatique");
        }
        if b.kit {
            for i in 0..if b.ssd { 1 } else { 2 } {
                if !b.taken[i] {
                    draw(piece(true), 562, 281 + i as i32 * 59);
                }
            }
        } else {
            draw(Rect::new(487, 326, 256, 144), 531, 256);
            if b.ssd {
                s.fill(Rect::new(562, 271, 211, 85), DARK);
                self.center(667, 312, TITLE, [255; 3], "SSD   /   1 To");
            }
        }
        if b.hand != Empty {
            let src = piece(b.hand == New);
            self.text(10, 443, SMALL, BLUE, "Main");
            if b.flipped {
                s.upside_down(&self.parts, src, src.moved(65, 427));
            } else {
                draw(src, 65, 427);
            }
            if !b.ssd && b.hand == New {
                self.panel(BUTTON, Turn.hit());
                self.center(379, 444, NORMAL, INK, "Retourner");
            }
        } else {
            self.text(
                19,
                445,
                SMALL,
                MUTED,
                if b.open && !b.ssd && b.kit {
                    match b.slots.iter().filter(|s| s.seated()).count() {
                        0 => "RAM clipsée   ·   0 / 2   ·   0 Go",
                        1 => "RAM clipsée   ·   1 / 2   ·   8 Go",
                        _ => "RAM clipsée   ·   2 / 2   ·   16 Go",
                    }
                } else if b.open {
                    "Sélectionne la pièce, puis sa destination."
                } else {
                    "Fiche à gauche    ·    Bouton ON à droite"
                },
            );
        }
        self.outline(b.controls()[d.cursor].hit());
    }
    pub(super) fn web(&self, d: &Activity, e: &Editor) {
        let s = self.screen;
        if !d.won {
            self.hint(d, d.description());
        }
        s.fill(SOURCE, DARK);
        self.text(24, 132, SMALL, MINT, "index.html");
        self.text(
            177,
            132,
            SMALL,
            [210, 224, 237],
            if e.link {
                "Cible attendue  #projets"
            } else {
                "Titre principal  ·  h1"
            },
        );
        let mut in_tag = false;
        for (i, c) in e.code.iter().enumerate() {
            if *c == '<' {
                in_tag = true;
            } else if *c == '>' {
                in_tag = false;
            }
            let x = 32 + 16 * (i % COLS) as i32;
            let y = 161 + 32 * (i / COLS) as i32;
            self.center(
                x,
                y,
                NORMAL,
                if "<>/=".contains(*c) {
                    MINT
                } else if in_tag && !e.link && c.is_ascii_digit() {
                    if *c == '1' {
                        MINT
                    } else {
                        [255, 191, 110]
                    }
                } else {
                    [255; 3]
                },
                c.encode_utf8(&mut [0; 4]),
            );
        }
        if !d.won {
            s.fill(
                Rect::new(
                    23 + 16 * (e.caret % COLS) as i32,
                    147 + 32 * (e.caret / COLS) as i32,
                    2,
                    28,
                ),
                [255, 194, 71, 255],
            );
        }
        self.panel(CARD, Rect::new(493, 114, 295, 107));
        self.text(509, 134, SMALL, MUTED, "APERÇU LOCAL");
        s.clip(Some(&Rect::new(502, 148, 274, 70)));
        match e.preview {
            Preview::Invalid => self.center(640, 181, NORMAL, RED, "HTML à corriger"),
            Preview::Title | Preview::Small => self.center(
                640,
                181,
                if e.preview == Preview::Title {
                    TITLE
                } else {
                    SMALL
                },
                INK,
                &e.label,
            ),
            Preview::Missing => {
                self.center(640, 164, NORMAL, BLUE, "Projets");
                self.center(640, 196, SMALL, RED, "Section introuvable");
            }
            Preview::Projects => {
                self.center(640, 164, NORMAL, BLUE, "Mes projets");
                self.center(640, 196, SMALL, INK, "01   /   Studio CIEL");
            }
        }
        s.clip(None);
        if d.won {
            self.paragraph(d.description(), 266, NORMAL, INK);
            return;
        }
        for (row, keys) in KEYS.iter().enumerate() {
            for (col, c) in keys.chars().enumerate() {
                let r = key_rect(row, col);
                s.fill(
                    r,
                    if "<>/=#\"".contains(c) {
                        DARK
                    } else {
                        [222, 232, 239, 255]
                    },
                );
                self.center(
                    r.x + 28,
                    r.y + 22,
                    NORMAL,
                    if "<>/=#\"".contains(c) { MINT } else { INK },
                    (if e.caps { c.to_ascii_uppercase() } else { c }).encode_utf8(&mut [0; 4]),
                );
            }
        }
        for (name, r) in COMMANDS {
            self.panel(
                if name == "Maj" && e.caps {
                    FOCUS
                } else {
                    BUTTON
                },
                r,
            );
            self.center(r.x + r.w / 2, r.y + 21, NORMAL, INK, name);
        }
        self.panel(PRIMARY, TEST);
        self.center(702, 452, NORMAL, [255; 3], "Tester");
    }
}
