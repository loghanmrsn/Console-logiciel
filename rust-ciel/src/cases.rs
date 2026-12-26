//! An investigation runs at a real station. Completing a free workshop never signs a report.
use crate::{
    activities::{Activity, Task},
    app::{Action, App, Page, Panel},
    platform::Rect,
    rooms::{Interaction, Zone},
    world::Face,
};
pub struct Case {
    pub name: &'static str,
    pub place: &'static str,
    pub zone: Zone,
    pub task: Task,
    pub brief: &'static str,
    pub tests: [(&'static str, &'static str); 3],
    pub fault: usize,
    pub hint: &'static str,
    pub proof: &'static str,
}
pub const CASES: [Case; 4] = [
    Case {
        name: "La tour silencieuse",
        place: "Informatique",
        zone: Zone::Hardware,
        task: Task::Ram,
        brief: "La tour de Lina s’arrête avant le logo. Compare les relevés du banc de test avant d’ouvrir le boîtier.",
        tests: [("Alimentation","Le testeur relève 12,1 V sur la ligne 12 V."),
            ("Mémoire","POST bloqué. La LED DRAM reste allumée. Le kit échoue sur le banc."),
            ("Moniteur","Le moniteur affiche l’image du portable témoin.")],
        fault: 1,
        hint: "Le POST vérifie notamment les barrettes avant de lancer le système.",
        proof: "POST terminé. Le système démarre et voit les 16 Go du nouveau kit."
    },
    Case {
        name: "La salle déconnectée",
        place: "Réseau",
        zone: Zone::Ethernet,
        task: Task::Link,
        brief: "Après le déplacement de la baie, les trois PC ont perdu Internet. Rétablis le réseau local, puis vérifie la liaison du switch au routeur.",
        tests: [("Serveur","Le service répond depuis la console locale du serveur."),
            ("Carte du PC","Le test en boucle de la carte Ethernet réussit."),
            ("Brassage","Les deux cordons pendent devant le switch. Aucun voyant de lien.")],
        fault: 2,
        hint: "Il faut deux ports libres du même VLAN, un à chaque extrémité logique.",
        proof: "Le réseau local fonctionne. Raccorde le switch au routeur de la salle."
    },
    Case {
        name: "Un titre introuvable",
        place: "Studio web",
        zone: Zone::Web,
        task: Task::Heading,
        brief: "Le lecteur d’écran ne trouve aucun titre principal. Corrige sa structure puis améliore le contraste du texte de Nora.",
        tests: [("Structure","L’inspecteur ne trouve qu’un titre h3 dans le document."),
            ("Style CSS","Sans la feuille de style, le niveau du titre ne change pas."),
            ("Contenu","Le texte attendu est présent, sans faute.")],
        fault: 0,
        hint: "L’ouverture et la fermeture du titre portent le même numéro.",
        proof: "Le titre principal est détecté. Vise un contraste de 4,5 ou plus."
    },
    Case {
        name: "Le poste de City CIEL",
        place: "Lycée Louise Michel",
        zone: Zone::Lab,
        task: Task::Ip4,
        brief: "Au lycée, seul PC-01 ne rejoint plus le serveur du laboratoire. Compare les tests de liaison et le plan IPv4.",
        tests: [("Cordon","Les huit conducteurs sont continus et le voyant de lien est vert."),
            ("Plan IPv4","PC-01 affiche un masque /16. La fiche de la salle impose /24."),
            ("Serveur","Depuis le poste voisin, le ping vers le serveur réussit.")],
        fault: 1,
        hint: "Avec /24, les trois premiers octets identifient le réseau.",
        proof: "Le plan /24 est cohérent et le serveur répond au ping de PC-01."
    }
];
// Three observed signals, then a confirmed diagnosis and a new successful repair.
pub const DIAG: u8 = 8;
pub const PROOF: u8 = 16;
pub fn control(i: usize, intro: bool, report: bool) -> Rect {
    if report {
        Rect::new(192, 355, 416, 60)
    } else if intro {
        Rect::new(44 + 365 * i as i32, 350, 346, 64)
    } else if i < 3 {
        Rect::new(34 + i as i32 * 248, 156, 236, 80)
    } else if i == 3 {
        Rect::new(35, 355, 215, 59)
    } else {
        Rect::new(266, 355, 495, 59)
    }
}
#[derive(Default)]
pub struct Session {
    pub adjustment: u8,
    pub active: bool,
    pub cursor: usize,
    pub probe: Option<usize>,
    pub hint: bool,
    pub awarded: bool,
}
impl Session {
    pub fn gray(&self) -> u8 {
        216 - 32 * self.adjustment
    }
    pub fn contrast(&self) -> f32 {
        let channel = self.gray() as f32 / 255.;
        let luminance = ((channel + 0.055) / 1.055).powf(2.4);
        1.05 / (luminance + 0.05)
    }
}
pub fn adjust(i: usize) -> Rect {
    Rect::new(72 + 338 * i as i32, 281, 318, 52)
}
impl App {
    pub fn investigating(&self, t: Task) -> bool {
        self.case.active
            && CASES[self.folder].task == t
            && CASES[self.folder].zone == self.game.stay.zone
    }
    pub fn desk(&mut self) {
        self.panel = Panel::Desk;
        self.game.stop();
        self.message = None;
        self.case.cursor = if self.journal.notes[self.folder] & (DIAG | PROOF) == DIAG {
            4
        } else {
            0
        };
        self.case.probe = None;
        self.case.hint = false;
    }
    pub fn case_action(&mut self, a: Action) {
        use Action::*;
        let id = self.folder;
        let c = &CASES[id];
        let mut j = self.journal;
        let notes = j.notes[id];
        let intro = self.page == Page::Menu;
        let report = !intro && (notes & PROOF != 0 || self.case.awarded);
        let extra = report && !self.case.awarded && matches!(c.task, Task::Link | Task::Heading);
        let n = if extra {
            3
        } else if report {
            1
        } else if intro {
            2
        } else {
            5
        };
        let required = if j.expert & (1 << id) == 0 { 2 } else { 3 };
        let s = &mut self.case;
        match a {
            Back | PauseKey => {
                self.panel = if intro { Panel::Cases } else { Panel::None };
                self.message = None;
                s.awarded = false;
                return;
            }
            Previous | Next => {
                s.cursor = (s.cursor + if a == Next { 1 } else { n - 1 }) % n;
                return;
            }
            Click(x, y) => {
                let Some(i) = (0..n).find(|&i| {
                    (if extra && i > 0 {
                        adjust(i - 1)
                    } else {
                        control(i, intro, report)
                    })
                    .overlaps(Rect::new(x, y, 1, 1))
                }) else {
                    return;
                };
                s.cursor = i;
            }
            Help if !intro && !report => {
                s.hint = !s.hint;
                return;
            }
            Confirm | Space => (),
            _ => return,
        }
        let i = s.cursor;
        self.message = None;
        if intro {
            if i == 0 {
                j.expert &= !(1 << id)
            } else {
                j.expert |= 1 << id
            }
            // Switching to expert requires collecting all evidence before repair.
            if i == 1 && notes & 7 != 7 && notes & PROOF == 0 {
                j.notes[id] &= !DIAG
            }
            if !self.update_journal(j) {
                return;
            }
            let station = c
                .zone
                .spots()
                .iter()
                .find(|p| p.interaction == Interaction::Start(c.task))
                .unwrap();
            self.game.go(c.zone, station.at, Face::Up);
            self.page = Page::Play;
            self.panel = Panel::None;
            self.case = Session {
                active: true,
                ..Session::default()
            };
            self.menu = 1;
            self.save();
        } else if s.awarded {
            s.awarded = false;
            self.panel = Panel::None;
        } else if report {
            if extra && i != 0 {
                s.adjustment = if c.task == Task::Heading {
                    if i == 1 {
                        s.adjustment.saturating_sub(1)
                    } else {
                        (s.adjustment + 1).min(6)
                    }
                } else {
                    match (s.adjustment, i) {
                        (_, 1) => 1,
                        (1, 2) => 2,
                        _ => {
                            self.message =
                                Some("Prends le câble de liaison du switch avant le raccordement.");
                            return;
                        }
                    }
                };
                return;
            }
            if c.task == Task::Heading && s.contrast() < 4.5 {
                self.message =
                    Some("Contraste insuffisant. Assombris le titre pour le rendre lisible.");
                return;
            }
            if c.task == Task::Link && s.adjustment != 2 {
                self.message =
                    Some("Le serveur local répond, mais aucun PC ne joint la passerelle.");
                return;
            }
            j.medals |= 1 << id;
            j.notes[id] = 0;
            if self.update_journal(j) {
                self.case.active = false;
                self.case.awarded = true;
            }
        } else if i < 3 {
            s.hint = false;
            s.probe = Some(i);
            j.notes[id] |= 1 << i;
            self.update_journal(j);
        } else if i == 3 {
            s.hint = !s.hint;
        } else {
            if notes & DIAG == 0 {
                if (notes & 7).count_ones() < required {
                    self.message = Some("Effectue les mesures demandées avant de conclure.");
                    return;
                }
                if s.probe != Some(c.fault) {
                    self.message =
                        Some("Ce test ne justifie pas la panne. Sélectionne le relevé anormal.");
                    return;
                }
                j.notes[id] |= DIAG;
                if self.update_journal(j) {
                    self.message = Some("Diagnostic confirmé. Lance la réparation.");
                }
                return;
            }
            self.panel = Panel::None;
            self.activity = Some(Activity::new(c.task, c.name, self.game.stay.progress));
        }
    }
}
