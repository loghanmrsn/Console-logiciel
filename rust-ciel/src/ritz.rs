//! First Ritz visit, from Godot's hotel_layout, hotel_story_ui and HotelService.
use crate::app::Action;
use crate::platform::Rect;
use crate::world::{Face, Game, V};

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Zone {
    #[default]
    Place,
    Hall,
    Local,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stay {
    pub zone: Zone,
    pub reserved: bool,
    pub clues: u8,
    pub repaired: bool,
}

impl Stay {
    pub fn valid(self) -> bool {
        self.clues <= ALL
            && (!self.repaired || self.clues == ALL)
            && (self.reserved || (self.zone != Zone::Local && self.clues == 0))
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Door {
    Enter,
    Leave,
    Reception,
    Local,
    Hall,
    Terminal,
}

impl Game {
    pub fn nearby(&self) -> Option<Door> {
        use Door::*;
        let V(x, y) = self.pos;
        // Interactions are on the accessible side of each wall or counter.
        match self.stay.zone {
            Zone::Place if (x - 900.).abs() <= 100. && (340.0..=470.).contains(&y) => Some(Enter),
            Zone::Hall if (x - 3200.).abs() <= 120. && y >= 3950. => Some(Leave),
            Zone::Hall
                if !self.stay.reserved
                    && (x - 3200.).abs() <= 165.
                    && (3560.0..=3720.).contains(&y) =>
            {
                Some(Reception)
            }
            Zone::Hall
                if self.stay.reserved
                    && (2260.0..=2410.).contains(&x)
                    && (3374.0..=3626.).contains(&y) =>
            {
                Some(Local)
            }
            Zone::Local if (x - 700.).abs() <= 140. && y >= 710. => Some(Hall),
            Zone::Local if (x - 800.).abs() <= 135. && (390.0..=555.).contains(&y) => {
                Some(Terminal)
            }
            _ => None,
        }
    }

    pub fn interact(&mut self, door: Door) -> Option<Diagnostic> {
        use Door::*;
        self.stop();
        let (zone, pos, face) = match door {
            Enter => (Zone::Hall, V(3200., 4000.), Face::Up),
            Leave => (Zone::Place, V(900., 430.), Face::Down),
            Reception => {
                self.stay.reserved = true;
                return None;
            }
            Local => (Zone::Local, V(700., 750.), Face::Up),
            Hall => (Zone::Hall, V(2390., 3500.), Face::Right),
            Terminal => {
                return Some(Diagnostic::new(if self.stay.repaired {
                    0
                } else {
                    self.stay.clues
                }))
            }
        };
        self.resume(Stay { zone, ..self.stay }, pos, face);
        None
    }
}

const ALL: u8 = 0b1111;
const EVIDENCE: [&str; 4] = [
    "Le serveur et l’onduleur sont alimentés. Aucun voyant d’alarme électrique.",
    "Le câble est branché. Le réseau et la liaison avec la réception fonctionnent.",
    "Disque rempli à 100 %. Les anciens journaux occupent tout l’espace disponible.",
    "Service arrêté. Impossible d’écrire de nouvelles données sur le disque plein.",
];

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Stage {
    Inspect,
    Cause,
    Repair,
    Success,
}

pub struct Diagnostic {
    pub stage: Stage,
    pub seen: u8,
    pub cursor: usize,
    pub note: &'static str,
    pub error: bool,
}

pub const QUIT: Rect = Rect::new(638, 14, 138, 46);
pub fn row(i: usize) -> Rect {
    Rect::new(38, 138 + 58 * i as i32, 724, 50)
}

impl Diagnostic {
    fn new(seen: u8) -> Self {
        Self {
            stage: Stage::Inspect,
            seen,
            cursor: 0,
            note: "La réception est bloquée. Consulte les quatre indices du serveur.",
            error: false,
        }
    }

    pub fn choices(&self) -> &'static [&'static str] {
        match self.stage {
            Stage::Inspect if self.seen == ALL => &[
                "Alimentation électrique",
                "Connexion réseau",
                "Espace disque",
                "Service de réservation",
                "Passer au diagnostic",
            ],
            Stage::Inspect => &[
                "Alimentation électrique",
                "Connexion réseau",
                "Espace disque",
                "Service de réservation",
            ],
            Stage::Cause => &[
                "Le câble réseau est débranché",
                "Le disque est saturé par les journaux",
                "Le serveur manque d’alimentation",
                "Revoir les indices",
            ],
            Stage::Repair => &[
                "Redémarrer sans libérer d’espace",
                "Désactiver le pare-feu",
                "Archiver les journaux puis relancer le service",
            ],
            Stage::Success => &["Retour au local", "Rejouer"],
        }
    }

    // True closes the terminal. A replay has its own mask and never rolls back a repair.
    pub fn handle(&mut self, action: Action, stay: &mut Stay) -> bool {
        use Action::*;
        let n = self.choices().len();
        match action {
            Back | PauseKey => return true,
            Previous => {
                self.cursor = (self.cursor + n - 1) % n;
                return false;
            }
            Next => {
                self.cursor = (self.cursor + 1) % n;
                return false;
            }
            Click(x, y) => {
                let point = Rect::new(x, y, 1, 1);
                if QUIT.overlaps(point) {
                    return true;
                }
                let Some(i) = (0..n).find(|&i| row(i).overlaps(point)) else {
                    return false;
                };
                self.cursor = i;
            }
            Space | Confirm => (),
            _ => return false,
        }
        let i = self.cursor;
        self.error = false;
        self.cursor = 0;
        match self.stage {
            Stage::Inspect if i < 4 => {
                self.seen |= 1 << i;
                stay.clues |= self.seen;
                self.note = EVIDENCE[i];
                self.cursor = (0..4).find(|k| self.seen & (1 << k) == 0).unwrap_or(4);
            }
            Stage::Inspect => {
                self.stage = Stage::Cause;
                self.note = "Pourquoi la réception ne peut-elle plus enregistrer de réservation ?";
            }
            Stage::Cause if i == 3 => *self = Self::new(self.seen),
            Stage::Cause if i == 1 => {
                self.stage = Stage::Repair;
                self.note="Le disque est plein. Comment rétablir les réservations sans perdre les journaux ?";
            }
            Stage::Cause => {
                self.error = true;
                self.note =
                    "Le courant et le réseau fonctionnent. Qu’est-ce qui empêche l’écriture ?";
            }
            Stage::Repair if i == 2 => {
                stay.repaired = true;
                self.stage = Stage::Success;
                self.note =
                    "Journaux archivés, service relancé. La réception confirme la chambre 206.";
            }
            Stage::Repair => {
                self.error = true;
                self.note =
                    "Il faut libérer de l’espace sur le disque avant de relancer le service.";
            }
            Stage::Success if i == 0 => return true,
            Stage::Success => *self = Self::new(0),
        }
        false
    }
}
