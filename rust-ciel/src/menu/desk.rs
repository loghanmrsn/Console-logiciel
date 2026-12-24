use super::*;
use crate::cases::{control, CASES, DIAG, PROOF};

impl Menu<'_> {
    pub(super) fn desk(&self, a: &App) {
        let i = a.folder;
        let c = &CASES[i];
        let s = &a.case;
        let n = a.journal.notes[i];
        let expert = a.journal.expert & (1 << i) != 0;
        let intro = a.page == Page::Menu;
        let report = !intro && (s.awarded || n & PROOF != 0);
        let measure = (n & 7).count_ones();
        let focus = |j| if s.cursor == j { FOCUS } else { BUTTON };
        let button = |j, label: &str| {
            let r = control(j, intro, report);
            let active = j == s.cursor || report;
            self.panel(if active { PRIMARY } else { BUTTON }, r);
            self.center(
                r.x + r.w / 2,
                r.y + r.h / 2,
                NORMAL,
                if active { [255; 3] } else { INK },
                label,
            );
        };
        self.text(38, 88, TITLE, INK, c.name);
        self.text(748 - self.width(NORMAL, c.place), 88, NORMAL, BLUE, c.place);
        if intro {
            self.panel(CARD, Rect::new(31, 117, 738, 205));
            self.text(
                48,
                147,
                SMALL,
                BLUE,
                if n & PROOF != 0 {
                    "RAPPORT À SIGNER"
                } else if n & DIAG != 0 {
                    "PANNE ISOLÉE"
                } else {
                    "DEMANDE D’INTERVENTION"
                },
            );
            self.paragraph(c.brief, 184, NORMAL, INK);
            self.text(
                48,
                285,
                SMALL,
                MUTED,
                &format!(
                    "{measure} / 3 relevés     ·     Sur place, touche Examiner ou appuie sur A."
                ),
            );
            button(0, "Guidé    ·    2 relevés");
            button(1, "Expert    ·    3 relevés");
            self.footer("Choisis un niveau pour rejoindre le poste.    ·    B   Journal");
        } else if report && !s.awarded && matches!(c.task, Task::Link | Task::Heading) {
            let html = c.task == Task::Heading;
            self.text(42, 130, NORMAL, INK, c.proof);
            self.panel(CARD, Rect::new(42, 158, 716, 104));
            if html {
                self.center(
                    214,
                    192,
                    NORMAL,
                    INK,
                    &format!(
                        "h1 {{ color: #{:02x}{:02x}{:02x} }}",
                        s.gray(),
                        s.gray(),
                        s.gray()
                    ),
                );
                self.center(
                    214,
                    231,
                    SMALL,
                    BLUE,
                    &format!("Contraste   {:.2} / 1", s.contrast()),
                );
                self.screen.fill(Rect::new(397, 170, 338, 80), [255; 4]);
                self.center(566, 210, TITLE, [s.gray(); 3], "Bienvenue");
            } else {
                let live = s.adjustment == 2;
                self.text(68, 188, NORMAL, INK, "PC 1     PC 2     PC 3");
                for j in 0..3 {
                    self.screen.fill(
                        Rect::new(82 + j * 74, 218, 20, 13),
                        if live {
                            [36, 151, 108, 255]
                        } else {
                            [221, 107, 62, 255]
                        },
                    );
                }
                self.text(310, 210, NORMAL, BLUE, "Switch");
                self.screen.fill(
                    Rect::new(392, 206, [36, 100, 154][s.adjustment as usize], 8),
                    [44, 144, 141, 255],
                );
                self.text(556, 210, NORMAL, BLUE, "Routeur");
                self.center(691, 210, SMALL, INK, if live { "3 / 3" } else { "0 / 3" });
            }
            for (j, text) in (if html {
                ["Éclaircir", "Assombrir"]
            } else {
                ["Prendre le cordon", "Brancher au routeur"]
            })
            .iter()
            .enumerate()
            {
                let r = crate::cases::adjust(j);
                self.panel(focus(j + 1), r);
                self.center(r.x + 159, r.y + 26, NORMAL, INK, text);
            }
            let r = control(0, false, true);
            self.panel(if s.cursor == 0 { PRIMARY } else { BUTTON }, r);
            self.center(
                400,
                385,
                NORMAL,
                if s.cursor == 0 { [255; 3] } else { INK },
                "Tester et valider le rapport",
            );
            self.footer(if html {
                "Sur fond blanc, un gris plus sombre améliore le contraste."
            } else {
                "Simulation locale   ·   Vérifie les trois voyants avant de valider."
            });
        } else if report {
            self.panel(CARD, Rect::new(32, 115, 736, 217));
            self.text(
                48,
                148,
                NORMAL,
                BLUE,
                if s.awarded {
                    "Dossier classé   ·   Médaille obtenue"
                } else {
                    "Rapport d’intervention"
                },
            );
            self.text(48, 192, NORMAL, INK, c.tests[c.fault].0);
            self.paragraph(
                match c.task {
                    Task::Link => {
                        "Liaison rétablie. Les trois postes joignent la passerelle simulée."
                    }
                    Task::Heading => "Le titre principal est lisible et son contraste dépasse 4,5.",
                    _ => c.proof,
                },
                228,
                NORMAL,
                INK,
            );
            self.text(
                48,
                302,
                SMALL,
                MUTED,
                if s.awarded {
                    "Le fond Aurore est disponible dans la boutique."
                } else {
                    "La réparation est testée. Valide le rapport pour classer le dossier."
                },
            );
            button(
                0,
                if s.awarded {
                    "Retour au poste"
                } else {
                    "Valider le rapport"
                },
            );
            self.footer("La médaille reste acquise si tu rejoues l’enquête.");
        } else {
            self.text(
                36,
                126,
                SMALL,
                BLUE,
                &format!(
                    "{}   ·   {} relevés sur {} requis",
                    if expert { "Expert" } else { "Guidé" },
                    measure,
                    if expert { 3 } else { 2 }
                ),
            );
            for j in 0..3 {
                let r = control(j, false, false);
                let known = n & (1 << j) != 0;
                self.panel(focus(j), r);
                self.center(r.x + 118, 184, NORMAL, INK, c.tests[j].0);
                self.center(
                    r.x + 118,
                    213,
                    SMALL,
                    BLUE,
                    if known { "Relire le test" } else { "Mesurer" },
                );
                if known {
                    self.screen.fill(
                        Rect::new(r.x + 12, 177, 6, 37),
                        if !expert && j == c.fault {
                            [220, 117, 52, 255]
                        } else {
                            [53, 151, 154, 255]
                        },
                    );
                }
                if s.probe == Some(j) {
                    self.screen
                        .fill(Rect::new(r.x + 113, 236, 10, 19), [31, 102, 128, 255]);
                }
            }
            self.panel(CARD, Rect::new(32, 253, 734, 85));
            self.paragraph(
                if s.hint {
                    c.hint
                } else if let Some(j) = s.probe {
                    c.tests[j].1
                } else if n & DIAG != 0 {
                    "Panne isolée. Tu peux reprendre la réparation."
                } else {
                    "Mesure les éléments, puis sélectionne le relevé suspect."
                },
                281,
                NORMAL,
                INK,
            );
            button(
                3,
                if s.hint {
                    "Masquer l’indice"
                } else {
                    "Indice   ·   Y"
                },
            );
            button(
                4,
                if n & DIAG != 0 {
                    "Réparer le poste"
                } else {
                    "Isoler la panne sélectionnée"
                },
            );
            self.footer("Flèches   Choisir       A   Tester ou valider       B   Retour au poste");
        }
    }
}
