//! Map catalogue. Positions and sizes are in Godot units, measured at the feet.
use crate::activities::{Activity, Task};
use crate::world::{Face, Game, V};

pub struct Map {
    pub id: &'static str,
    pub name: &'static str,
    pub size: V,
    pub zoom: f32,
    pub walls: &'static str,
    pub art: &'static [u8],
}

// Shop floors are already sampled at the game's fixed zoom. Collision maps
// keep their original world coordinates. No resize or extra assets at run time.
macro_rules! floor {
    (Hardware,$path:literal,$id:literal) => {
        include_bytes!("../assets/compact/hardware.png")
    };
    (Storage,$path:literal,$id:literal) => {
        include_bytes!("../assets/compact/storage.png")
    };
    (Ethernet,$path:literal,$id:literal) => {
        include_bytes!("../assets/compact/ethernet.png")
    };
    (Web,$path:literal,$id:literal) => {
        include_bytes!("../assets/compact/studio.png")
    };
    ($zone:ident,$path:literal,$id:literal) => {
        include_bytes!(concat!("../assets/", $path, $id, ".png"))
    };
}
macro_rules! maps {
    ($($zone:ident,$path:literal,$id:literal,$name:literal,$w:literal,$h:literal,$z:expr;)+) => {
        #[derive(Clone, Copy, PartialEq, Debug)]
        pub enum Zone { $($zone,)+ }
        impl Zone {
            pub fn map(self) -> &'static Map {
                // One address per room, even when LLVM inlines map() in multiple units.
                static MAPS:&[Map]=&[$(Map {
                    id:$id, name:$name,size:V($w,$h),zoom:$z,
                    walls:include_str!(concat!("../assets/",$path,$id,".txt")),
                    art:floor!($zone,$path,$id),
                },)+];
                &MAPS[self as usize]
            }
            pub fn parse(id:&str) -> Option<Self> {
                match id {$($id=>Some(Self::$zone),)+ _=>None}
            }
        }
    };
}
maps! {
Place,"","courtyard","Place des Tilleuls",4520.,3060.,crate::world::ZOOM;
Hall,"ritz/","building_02","Hôtel Ritz",6400.,4200.,0.55;
Local,"ritz/","hotel_it","Ritz · local",1400.,900.,0.8;
School,"rooms/","school_reception","Louise Michel",1600.,1100.,0.8;
A,"rooms/","room_01","Bâtiment A",1000.,520.,0.82;
Ctf,"rooms/","ctf_lobby","Sudo Hack",1800.,1300.,0.72;
Web,"ateliers/","studio","Studio web",1400.,920.,0.64;
Hardware,"rooms/","hardware","Informatique",1400.,920.,0.64;
Storage,"rooms/","storage","Serveurs",1400.,920.,0.64;
Ethernet,"rooms/","ethernet","Réseau",1400.,920.,0.64;
Bakery,"rooms/","bakery","Boulangerie",1400.,920.,0.68;
Grocery,"rooms/","grocery","Épicerie du centre",1400.,920.,0.68;
Pharmacy,"rooms/","pharmacy","Pharmacie",1400.,920.,0.68;
Post,"rooms/","post","La Poste",1400.,920.,0.68;
Cafe,"rooms/","cafe","Café des amis",1400.,920.,0.68;
Mayor,"rooms/","mayor","Mairie",1400.,920.,0.68;
Media,"rooms/","media","Médiathèque",1400.,920.,0.68;
Library,"rooms/","library","Bibliothèque",1400.,920.,0.68;
Flowers,"rooms/","flowers","Fleuriste",1400.,920.,0.68;
Restaurant,"rooms/","restaurant","Restaurant",1400.,920.,0.68;
Passage,"rooms/","school_passage","Couloir ateliers",3000.,700.,0.68;
Workshop,"rooms/","school_workshop","1 · BAC PRO CIEL",2600.,1800.,0.66;
Tne,"rooms/","school_tne","2 · 2TNE",2400.,1600.,0.68;
Meeting,"rooms/","school_meeting","3 · Réunion",1800.,1300.,0.68;
Cyber,"rooms/","school_cyber","4 · Cyber",2000.,1400.,0.68;
Fed,"rooms/","school_fed","5 · BTS FED",2400.,1700.,0.68;
Corridor,"rooms/","school_hall","Couloir sécurisé",1000.,1800.,0.8;
Lab,"rooms/","school_network_lab","City CIEL",2200.,1600.,0.68;
}
impl Default for Zone {
    fn default() -> Self {
        Self::Place
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stay {
    pub zone: Zone,
    // Preserve the old reservation exactly, even after leaving the hotel.
    pub reserved: bool,
    pub clues: u8,
    pub repaired: bool,
    // Bits 0..5: shops, 6..8: City CIEL, 9..11: secure door, 12..13: studio, 14: HDMI.
    pub progress: u16,
}
impl Stay {
    pub fn valid(self) -> bool {
        self.clues <= 15
            && (!self.repaired || self.clues == 15)
            && (self.reserved || (self.zone != Zone::Local && self.clues == 0))
            && self.progress < 32768
    }
}
use Zone::*;
pub struct Entrance {
    pub room: Zone,
    pub outside: V,
    pub landing: V,
    pub spawn: V,
    pub exit: V,
}
const fn shop(room: Zone, x: f32, y: f32) -> Entrance {
    Entrance {
        room,
        outside: V(x, y + 47.),
        landing: V(x, y + 106.),
        spawn: V(700., 704.),
        exit: V(700., 820.),
    }
}
pub const ENTRANCES: &[Entrance] = &[
    Entrance {
        room: Hall,
        outside: V(900., 370.),
        landing: V(900., 430.),
        spawn: V(3200., 4000.),
        exit: V(3200., 4050.),
    },
    Entrance {
        room: School,
        outside: V(2360., 585.),
        landing: V(2360., 650.),
        spawn: V(800., 900.),
        exit: V(800., 980.),
    },
    Entrance {
        room: A,
        outside: V(900., 1060.),
        landing: V(900., 980.),
        spawn: V(150., 408.),
        exit: V(150., 444.),
    },
    Entrance {
        room: Ctf,
        outside: V(3665., 1485.),
        landing: V(3665., 1550.),
        spawn: V(900., 1100.),
        exit: V(900., 1150.),
    },
    shop(Web, 3690., 947.),
    shop(Hardware, 560., 1250.),
    shop(Storage, 1020., 1250.),
    shop(Ethernet, 1480., 1250.),
    shop(Bakery, 685., 1770.),
    shop(Grocery, 1395., 1770.),
    shop(Pharmacy, 4155., 1420.),
    shop(Post, 3665., 1940.),
    shop(Cafe, 1415., 2760.),
    shop(Mayor, 2610., 2760.),
    shop(Media, 3335., 2760.),
    shop(Library, 4065., 2760.),
    shop(Flowers, 4155., 1940.),
    shop(Restaurant, 685., 2760.),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Interaction {
    Travel(Zone, V, Face),
    Start(Task),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub at: V,
    pub label: &'static str,
    pub interaction: Interaction,
}
use Interaction::*;
use Task::*;
const fn point(x: f32, y: f32, label: &'static str, task: Task) -> Spot {
    Spot {
        at: V(x, y),
        label,
        interaction: Start(task),
    }
}
const fn door(x: f32, y: f32, label: &'static str, room: Zone, dx: f32, dy: f32) -> Spot {
    Spot {
        at: V(x, y),
        label,
        interaction: Travel(room, V(dx, dy), Face::Up),
    }
}
const PC:&str="Un poste cyber réunit écran, clavier, souris et unité centrale. La prise Ethernet relie le poste au commutateur de la baie.";
impl Zone {
    // The compact Godot corridor exposed only workshop 1. Restore the other
    // doorways using school_passage_* checkpoints from school_layout.gd.
    pub fn spots(self) -> &'static [Spot] {
        match self {
            Web => {
                const {
                    &[
                        point(400., 555., "Nora · Titre HTML", Heading),
                        point(1000., 540., "Réparer le lien", WebLink),
                    ]
                }
            }
            Hardware => {
                const {
                    &[
                        point(376., 532., "Mémoire RAM", Ram),
                        point(625., 532., "Écran noir", Video),
                        point(1020., 532., "Remplacer le SSD", Ssd),
                    ]
                }
            }
            Storage => {
                const {
                    &[
                        point(376., 532., "État des disques", Disk),
                        point(1020., 532., "Restaurer une copie", Backup),
                    ]
                }
            }
            Ethernet => {
                const {
                    &[
                        point(376., 532., "Port Ethernet", Port),
                        point(1020., 532., "Relier le réseau", Link),
                    ]
                }
            }
            Local => const { &[door(700., 800., "Retour au hall", Hall, 2390., 3500.)] },
            School => const { &[point(710., 620., "Parler à la surveillante", Guide)] },
            Passage => {
                const {
                    &[
                        door(155., 350., "Retour à l’accueil", School, 960., 800.),
                        door(
                            1400.,
                            150.,
                            "Atelier 1 · BAC PRO CIEL",
                            Workshop,
                            1300.,
                            1600.,
                        ),
                        door(2150., 150., "Atelier 2 · 2TNE", Tne, 1200., 1400.),
                        door(900., 550., "Atelier 3 · Réunion", Meeting, 900., 1100.),
                        door(1750., 550., "Atelier 4 · Cyber", Cyber, 1000., 1210.),
                        door(2700., 150., "Atelier 5 · BTS FED", Fed, 1200., 1500.),
                    ]
                }
            }
            Workshop => {
                const {
                    &[
                door(150.,730.,"City CIEL · Réseau",Lab,1000.,1370.),
                door(1300.,1670.,"Retour au couloir",Passage,1400.,295.),
                point(460.,540.,"Imprimante 3D",Info("Le plateau reçoit les pièces imprimées couche par couche à partir de filament. Attends que la buse refroidisse avant toute manipulation.")),
                point(1190.,540.,"Ordinateurs portables",Info("Ces portables servent à préparer le code et à programmer les cartes de l’atelier.")),
                point(460.,990.,"Électronique",Info("Le multimètre mesure tension, courant et résistance. L’oscilloscope montre comment un signal évolue dans le temps. Ici, on travaille en basse tension.")),
                point(1160.,950.,"Ordinateur fixe",Info(PC)),
                point(2020.,570.,"Boxes techniques",Info("L’allée de l’atelier dessert des boxes de systèmes techniques, des établis et des équipements pédagogiques sous la charpente métallique.")),
            ]
                }
            }
            Lab => {
                const {
                    &[
                door(1000.,1460.,"Atelier CIEL",Workshop,150.,730.),
                point(850.,330.,"Cours IPv4 et IPv6",Info("IPv4 utilise 32 bits. En /24, 8 bits restent pour les hôtes. IPv6 utilise 128 bits, souvent avec un préfixe /64 sur un LAN. Un switch relie un réseau local. Un routeur relie des réseaux distincts via une passerelle.")),
                point(420.,740.,"PC-01 · IPv4",Ip4),point(1000.,740.,"PC-02 · IPv6",Ip6),point(1770.,940.,"Routage",Routing)]
                }
            }
            Cyber => {
                const {
                    &[
                door(1800.,1100.,"Couloir sécurisé",Corridor,500.,1550.),
                door(1000.,1270.,"Retour à l’accueil",School,960.,800.),
                point(1630.,320.,"Baie pédagogique",Info("Commutateur, routeur, panneau de brassage et onduleur forment la baie. Le laboratoire reste isolé du réseau réel.")),
                point(850.,220.,"Tableau de cours",Info("Observe les six postes, puis repère les câbles et la baie réseau à droite du tableau.")),
                point(1790.,790.,"Banc de mesure",Info("Ce banc rassemble des appareils de mesure, une platine technique et des rangements à côté de la salle informatique.")),
                point(410.,540.,"Poste cyber 01",Info(PC)),point(920.,540.,"Poste cyber 02",Info(PC)),point(1430.,540.,"Poste cyber 03",Info(PC)),
                point(410.,870.,"Poste cyber 04",Info(PC)),point(920.,870.,"Poste cyber 05",Info(PC)),point(1430.,870.,"Poste cyber 06",Info(PC)),
            ]
                }
            }
            Corridor => {
                const {
                    &[
                        door(500., 1640., "Retour salle cyber", Cyber, 1800., 1100.),
                        point(850., 700., "Porte sécurisée", Wires),
                    ]
                }
            }
            Tne => {
                const {
                    &[door(1200.,1470.,"Retour au couloir",Passage,2150.,285.),point(470.,500.,"Platines de câblage",Info("Repère les composants sur les platines verticales avant de lire le schéma et de préparer les connexions. Les cloisons séparent les postes.")),point(1200.,900.,"Établi de préparation",Info("Prépare les outils et appareils de mesure sur le plan de travail. Classe les petits composants dans les tiroirs voisins."))]
                }
            }
            Meeting => {
                const {
                    &[door(900.,1170.,"Retour au couloir",Passage,900.,415.),point(880.,290.,"Tableau de projet",Info("Ce tableau sert à expliquer un montage et à présenter les résultats de l’équipe.")),point(1090.,700.,"Table de projet",Info("Regroupez les documents, répartissez les tâches et préparez le travail en atelier."))]
                }
            }
            Fed => {
                const {
                    &[door(1200.,1570.,"Retour au couloir",Passage,2700.,285.),point(1180.,550.,"Régulation",Info("Repère les voyants et commandes de l’armoire avant d’étudier la régulation des équipements du bâtiment.")),point(1910.,1060.,"Banc hydraulique",Info("Repère le réservoir, les canalisations, le circulateur et les instruments qui mesurent le débit et la température du fluide."))]
                }
            }
            _ => const { &[] },
        }
    }
}
impl Game {
    pub fn nearby(&self) -> Option<Spot> {
        let zone = self.stay.zone;
        for e in ENTRANCES {
            if zone == Place && (self.pos - e.outside).length() <= 110. {
                return Some(Spot {
                    at: e.outside,
                    label: "Entrer",
                    interaction: Travel(e.room, e.spawn, Face::Up),
                });
            }
            if zone == e.room && (self.pos - e.exit).length() <= 120. {
                return Some(Spot {
                    at: e.exit,
                    label: "Sortir",
                    interaction: Travel(
                        Place,
                        e.landing,
                        if zone == A { Face::Up } else { Face::Down },
                    ),
                });
            }
        }
        zone.spots()
            .iter()
            .copied()
            .filter(|s| (self.pos - s.at).length() <= 122.)
            .min_by(|a, b| {
                (self.pos - a.at)
                    .length()
                    .total_cmp(&(self.pos - b.at).length())
            })
    }
    pub fn go(&mut self, zone: Zone, pos: V, face: Face) {
        self.resume(Stay { zone, ..self.stay }, pos, face);
        debug_assert!(self.can_stand(pos), "{zone:?} {pos:?}");
    }
    pub fn interact(&mut self, spot: Spot) -> Option<Activity> {
        self.stop();
        match spot.interaction {
            Travel(zone, pos, face) => self.go(zone, pos, face),
            Start(Wires) if self.stay.progress & 0xe00 == 0xe00 => {
                self.go(Passage, V(250., 350.), Face::Right)
            }
            Start(task) => return Some(Activity::new(task, spot.label, self.stay.progress)),
        }
        None
    }
}
