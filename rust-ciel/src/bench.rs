//! Side view of a powered-off tower. Both touch and keyboard use these hit boxes.
use crate::platform::Rect;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Old,
    Empty,
    New,
}
use Part::*;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gesture {
    Plug,
    Panel,
    Power,
    Clip(usize, usize),
    Slot(usize),
    Mat,
    OpenKit,
    Pick(usize),
    Turn,
    Inspect,
    Drive,
    Lock,
}
use Gesture::*;
impl Gesture {
    pub fn hit(self) -> Rect {
        match self {
            Plug => Rect::new(1, 326, 106, 65),
            Power => Rect::new(445, 326, 66, 65),
            Panel => Rect::new(70, 119, 435, 205),
            Clip(i, j) => Rect::new(203 + j as i32 * 246, 167 + i as i32 * 84, 45, 54),
            Slot(i) => Rect::new(248, 167 + i as i32 * 84, 201, 54),
            Mat => Rect::new(529, 107, 261, 138),
            OpenKit => Rect::new(529, 254, 261, 148),
            Pick(i) => Rect::new(539, 269 + i as i32 * 59, 240, 58),
            Turn => Rect::new(275, 418, 207, 52),
            Inspect => Rect::new(497, 418, 289, 52),
            Lock => Rect::new(330, 328, 98, 59),
            Drive => Rect::new(117, 328, 202, 59),
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct SlotState {
    pub part: Part,
    pub closed: [bool; 2],
}
impl SlotState {
    pub fn seated(self) -> bool {
        self.part == New && self.closed == [true, true]
    }
}
pub struct Bench {
    pub ssd: bool,
    pub plugged: bool,
    pub open: bool,
    pub kit: bool,
    pub slots: [SlotState; 2],
    pub taken: [bool; 2],
    pub mat: usize,
    pub hand: Part,
    pub flipped: bool,
    pub checked: bool,
    pub booted: bool,
}
impl Bench {
    pub fn new(ssd: bool) -> Self {
        Self {
            ssd,
            plugged: true,
            open: false,
            kit: false,
            slots: [SlotState {
                part: Old,
                closed: [true; 2],
            }; 2],
            taken: [false; 2],
            mat: 0,
            hand: Empty,
            flipped: false,
            checked: false,
            booted: false,
        }
    }
    fn count(&self) -> usize {
        if self.ssd {
            1
        } else {
            2
        }
    }
    pub fn controls(&self) -> Controls {
        let mut v = Controls {
            items: [Mat; 13],
            len: 0,
        };
        for g in [Plug, Power, Mat] {
            v.push(g);
        }
        if !self.open {
            v.push(Panel);
        } else {
            if self.ssd {
                v.push(Drive);
                if self.slots[0].part == New && !self.slots[0].seated() {
                    v.push(Lock);
                }
            } else {
                for i in 0..2 {
                    for g in [Clip(i, 0), Slot(i), Clip(i, 1)] {
                        v.push(g);
                    }
                }
            }
            if self.hand == New && !self.ssd {
                v.push(Turn);
            }
            v.push(Inspect);
        }
        if !self.kit {
            v.push(OpenKit);
        } else {
            for i in 0..self.count() {
                if !self.taken[i] {
                    v.push(Pick(i));
                }
            }
        }
        v
    }
    pub fn hint(&self) -> &'static str {
        if self.checked && !self.open {
            return if self.plugged {
                "Démarre la tour avec le bouton ON."
            } else {
                "Rebranche le cordon d’alimentation à gauche."
            };
        }
        if self.plugged {
            return "Tour éteinte. Débranche la fiche à gauche avant de l’ouvrir.";
        }
        if !self.open {
            return "Touche le panneau latéral pour l’enlever.";
        }
        if self.checked {
            return "Contrôle terminé. Remets le panneau latéral.";
        }
        if self.hand == Old {
            return "Dépose la pièce retirée sur le tapis vert à droite.";
        }
        if self.ssd {
            return match self.slots[0].part {
                Old => "La copie est prête. Retire le SSD de 256 Go de sa baie.",
                Empty if !self.kit => "Ouvre la boîte du nouveau SSD.",
                Empty if self.hand == New => "Place le SSD dans la baie libre, en bas à gauche.",
                Empty => "Prends le SSD de 1 To dans la boîte.",
                New if !self.slots[0].seated() => {
                    "Touche la vis orange pour fixer le SSD dans la baie."
                }
                New => "SSD fixé. Vérifie la fixation avant de refermer.",
            };
        }
        if self
            .slots
            .iter()
            .any(|s| s.part == Old && s.closed == [false; 2])
        {
            return "Les deux loquets sont ouverts. Touche la barrette pour la retirer.";
        }
        if self.mat < 2 {
            return "Ouvre les deux loquets verts aux extrémités de chaque barrette.";
        }
        if !self.kit {
            return "Ouvre le kit de deux barrettes fourni par le vendeur.";
        }
        if self.slots.iter().any(|s| s.part == New && !s.seated()) {
            return "Appuie aux deux extrémités orange pour enclencher les loquets.";
        }
        if self.slots.iter().all(|s| s.seated()) {
            return "Vérifie les quatre loquets avant de refermer la tour.";
        }
        if self.hand == New {
            return "Aligne le repère orange de l’encoche puis touche un support libre.";
        }
        "Prends une barrette dans la boîte. Ne la touche que par les bords."
    }
    pub fn apply(&mut self, g: Gesture) -> Result<(), &'static str> {
        match g {
            Plug if self.open => return Err("Referme la tour avant de rebrancher la fiche."),
            Plug => self.plugged = !self.plugged,
            Panel if self.plugged => {
                return Err("Débranche d’abord la fiche noire en bas à gauche.")
            }
            Panel => self.open = true,
            Power if self.open || !self.plugged => {
                return Err("La tour doit être fermée et alimentée.")
            }
            Power if !self.checked => {
                return Err("Installe et vérifie les nouvelles pièces avant le démarrage.")
            }
            Power => self.booted = true,
            Clip(i, j) => {
                let s = &mut self.slots[i];
                if s.part == Empty {
                    return Err("Laisse ce loquet ouvert pour insérer la barrette.");
                }
                s.closed[j] = !s.closed[j];
                self.checked = false;
            }
            Slot(i) | Pick(i) if i >= self.count() => return Err("Emplacement absent."),
            Slot(i) => {
                let s = &mut self.slots[i];
                match s.part {
                    Old if self.hand != Empty => return Err("Pose d’abord la pièce sur le tapis."),
                    Old if s.closed != [false; 2] => {
                        return Err("Un loquet retient encore la barrette.")
                    }
                    Old => {
                        s.part = Empty;
                        self.hand = Old;
                    }
                    New if !s.seated() => {
                        return Err("Appuie sur les deux loquets orange pour terminer la pose.")
                    }
                    New => return Err("Cette barrette est déjà en place."),
                    Empty if self.hand != New => {
                        return Err("Prends une nouvelle barrette dans le kit.")
                    }
                    Empty if self.flipped => {
                        return Err("Encoche inversée. Retourne la barrette sans forcer.")
                    }
                    Empty => {
                        s.part = New;
                        self.hand = Empty;
                    }
                }
            }
            Lock if self.ssd && self.slots[0].part == New => self.slots[0].closed = [true; 2],
            Lock => return Err("Insère le SSD avant de le visser."),
            Drive => match self.slots[0].part {
                Old => {
                    self.slots[0].part = Empty;
                    self.hand = Old;
                }
                Empty if self.hand == New => {
                    self.slots[0].part = New;
                    self.slots[0].closed = [false; 2];
                    self.hand = Empty;
                }
                _ => return Err("Vérifie la baie et le SSD sélectionné."),
            },
            Mat if self.hand == Old => {
                self.mat += 1;
                self.hand = Empty;
            }
            Mat => return Err("Le tapis sert à ranger les anciennes pièces."),
            OpenKit if self.mat != self.count() => {
                return Err("Dépose toutes les anciennes pièces sur le tapis avant d’ouvrir.")
            }
            OpenKit => self.kit = true,
            Pick(_) if self.hand != Empty => {
                return Err("Installe la pièce en main avant d’en prendre une autre.")
            }
            Pick(i) => {
                self.taken[i] = true;
                self.hand = New;
                self.flipped = !self.ssd && i == 0;
            }
            Turn => self.flipped = !self.flipped,
            Inspect if self.checked => self.open = false,
            Inspect if self.slots[..self.count()].iter().all(|s| s.seated()) => self.checked = true,
            Inspect if self.ssd && self.slots[0].part == New => {
                return Err("Le SSD bouge encore. Serre la vis orange.")
            }
            Inspect if self.ssd => {
                return Err("Place le nouveau SSD dans sa baie avant de le fixer.")
            }
            Inspect => return Err("Il faut deux barrettes neuves et quatre loquets verts."),
        }
        Ok(())
    }
}

// Three fixed controls, six slot targets, rotate, inspect and up to two parts.
pub struct Controls {
    items: [Gesture; 13],
    len: usize,
}
impl Controls {
    fn push(&mut self, g: Gesture) {
        self.items[self.len] = g;
        self.len += 1;
    }
}
impl std::ops::Deref for Controls {
    type Target = [Gesture];
    fn deref(&self) -> &[Gesture] {
        &self.items[..self.len]
    }
}
