//! Offline workbenches. Every control has one rectangle for drawing and hit testing.
use crate::{app::Action, platform::Rect, rooms::Stay};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Task {
    Ram,
    Ssd,
    Disk,
    Backup,
    Port,
    Link,
    Ip4,
    Ip6,
    Routing,
    Wires,
    Info(&'static str),
    Guide,
    Plan,
}
use Task::*;
pub const MISSIONS: [Task; 9] = [Ram, Ssd, Disk, Backup, Port, Link, Ip4, Ip6, Routing];
pub const QUIT: Rect = Rect::new(647, 12, 129, 46);
pub const RESET: Rect = Rect::new(24, 381, 172, 49);
pub const RUN: Rect = Rect::new(488, 381, 288, 49);
impl Task {
    pub fn bit(self) -> u16 {
        MISSIONS
            .iter()
            .position(|&t| t == self)
            .map_or(0, |i| 1 << i)
    }
    pub fn brief(self) -> &'static str {
        match self {
            Ram => "PC fixe éteint · DDR4 DIMM · 16 Go maximum. Choisis puis insère un module.",
            Ssd => "Prépare le remplacement du SSD. Touche les étapes dans l’ordre.",
            Disk => "Serveur en maintenance. Repère le disque défaillant et lance son diagnostic.",
            Backup => "Récupère les 128 fichiers du projet. Utilise une copie de test isolée.",
            Port => {
                "PC sur P3, atelier sur VLAN 10. Débranche le cordon du PC puis change de port."
            }
            Link => {
                "Relie chaque appareil à un port libre du VLAN 10. Choisis l’appareil puis le port."
            }
            Wires => "Porte sécurisée · Relie chaque fil à la borne de même couleur.",
            Ip4 => "PC-01 · 192.168.50.42/24. Touche chaque champ pour régler le LAN.",
            Ip6 => "PC-02 · 2001:db8:50:1::42/64. Règle les trois champs du réseau.",
            Routing => "PC 192.168.50.42/24 vers 192.168.60.10/24 · Routeur local 192.168.50.1",
            Info(text) => text,
            Guide => "Bonjour ! Je peux vous accompagner jusqu’au couloir des ateliers.",
            Plan => "Les trois boutiques CIEL sont sur la façade sud du bâtiment A.",
        }
    }
    pub fn solution(self) -> &'static str {
        match self {
            Ram=>"Le PC détecte 16 Go. Le format DIMM, la génération DDR4 et la capacité prise en charge doivent tous correspondre. Une SO-DIMM est plus courte.",
            Ssd=>"Les données sont à l’abri avant le démontage. Une fois le PC hors tension, on peut remplacer le disque, restaurer le système puis contrôler le démarrage et les fichiers.",
            Disk=>"La baie 3 cumule erreurs de lecture et alerte SMART. Son numéro de série permet de localiser le disque sans retirer un disque sain. On vérifie les sauvegardes avant tout remplacement.",
            Backup=>"Les 128 fichiers de la copie isolée sont lisibles et leur empreinte correspond. Une sauvegarde annoncée comme terminée ne garantit pas une restauration exploitable.",
            Port=>"Le PC et le serveur communiquent. Le voyant du port 3 était allumé, mais il appartenait au VLAN invité. Un lien physique ne suffit pas pour rejoindre le réseau de l’atelier.",
            Link=>"Le test de liaison réussit. Le commutateur Ethernet relie le PC et le serveur par deux ports distincts du même VLAN, avec un câble par appareil.",
            Wires=>"Les liaisons A vers 3, B vers 2 et C vers 1 rétablissent le circuit. La porte reste déverrouillée pour ce profil.",
            Ip4=>"/24 laisse 8 bits pour les hôtes. Le masque est 255.255.255.0. Le réseau finit par .0 et la diffusion par .255. Le dernier hôte est .254.",
            Ip6=>"Une adresse IPv6 contient 128 bits. Dans cet exercice, les 64 premiers désignent le réseau 2001:db8:50:1::/64. Les autres identifient l’interface.",
            Routing=>"Les deux réseaux /24 sont distincts. La passerelle 192.168.50.1 transmet les paquets vers 192.168.60.0/24. Une route de retour est également nécessaire.",
            _=>"",
        }
    }
}

pub struct Button {
    pub rect: Rect,
    pub text: String,
    pub active: bool,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Event {
    StayHere,
    Close,
    Escort,
    Unlock,
}
pub struct Activity {
    pub task: Task,
    pub title: &'static str,
    pub cursor: usize,
    pub won: bool,
    pub message: &'static str,
    pub error: bool,
    selected: Option<usize>,
    order: Vec<usize>,
    inserted: bool,
    // Mock file identifiers. The simulation never accesses user files.
    sandbox: Vec<u8>,
    pub cables: [Option<usize>; 3],
    fields: [usize; 3],
    pub locked: bool,
}
impl Activity {
    pub fn new(task: Task, title: &'static str, progress: u16) -> Self {
        let mut cables = [None; 3];
        if task == Port {
            cables[0] = Some(2);
        }
        if task == Wires {
            for (i, c) in cables.iter_mut().enumerate() {
                if progress & (1 << (9 + i)) != 0 {
                    *c = Some(2 - i);
                }
            }
        }
        let locked = matches!(task, Ip6 | Routing) && progress & (task.bit() >> 1) == 0;
        Self {
            task,
            title,
            cursor: 0,
            won: false,
            message: "",
            error: false,
            selected: None,
            order: vec![],
            inserted: false,
            sandbox: Vec::new(),
            cables,
            fields: [0; 3],
            locked,
        }
    }
    pub fn description(&self) -> &'static str {
        if self.locked {
            "Valide le poste précédent. Commence par PC-01 (IPv4), puis PC-02 (IPv6) avant de configurer le routeur."
        } else if self.won {
            self.task.solution()
        } else {
            self.task.brief()
        }
    }
    pub fn buttons(&self) -> Vec<Button> {
        let mut buttons = Vec::new();
        let mut add = |rect, text: String, active| buttons.push(Button { rect, text, active });
        if self.locked || matches!(self.task, Info(_) | Plan) {
            add(RUN, "Retour".into(), false);
        } else if self.won {
            add(
                RUN,
                if self.task == Wires {
                    "Passer la porte"
                } else {
                    "Rejouer"
                }
                .into(),
                false,
            );
            add(RESET, "Retour".into(), false);
        } else if self.task == Guide {
            add(
                Rect::new(118, 215, 564, 62),
                "M’emmener au couloir des ateliers".into(),
                false,
            );
            add(Rect::new(118, 296, 564, 58), "Rien".into(), false);
        } else {
            let selected = self.selected;
            let row = |i: usize| Rect::new(40, 119 + 51 * i as i32, 720, 47);
            let mut run = "Vérifier";
            match self.task {
                Ram => {
                    for (i, label) in [
                        "DDR5  DIMM  8 Go",
                        "DDR4  DIMM  16 Go",
                        "DDR4  SO-DIMM  8 Go",
                    ]
                    .iter()
                    .enumerate()
                    {
                        add(
                            Rect::new(28 + 250 * i as i32, 148, 238, 76),
                            label.to_string(),
                            selected == Some(i),
                        );
                    }
                    add(
                        Rect::new(108, 271, 584, 62),
                        if self.inserted {
                            "Module inséré · DIMM A1"
                        } else {
                            "Insérer dans le support DIMM A1"
                        }
                        .into(),
                        self.inserted,
                    );
                    run = "Démarrer le PC";
                }
                Ssd => {
                    for (i, t) in [
                        "Restaurer le système sur le nouveau SSD",
                        "Éteindre le PC et débrancher l’alimentation",
                        "Vérifier le démarrage et les fichiers",
                        "Sauvegarder et vérifier les données",
                        "Retirer l’ancien SSD et monter le nouveau",
                    ]
                    .iter()
                    .enumerate()
                    {
                        let n = self.order.iter().position(|&s| s == i);
                        add(
                            row(i),
                            format!(
                                "{}     {t}",
                                n.map_or("·".to_owned(), |v| (v + 1).to_string())
                            ),
                            n.is_some(),
                        );
                    }
                }
                Disk => {
                    for (i, t) in [
                        "01     ST-408     32 °C        0 erreur          SMART  OK",
                        "02     ST-417     36 °C        0 erreur          SMART  OK",
                        "03     ST-421     35 °C      86 erreurs        SMART  ALERTE",
                        "04     ST-430     38 °C        0 erreur          SMART  OK",
                    ]
                    .iter()
                    .enumerate()
                    {
                        add(row(i), t.to_string(), selected == Some(i));
                    }
                    run = "Tester la baie choisie";
                }
                Backup => {
                    for (i, t) in [
                        "08 h 00    ·    128 fichiers    ·    copie complète",
                        "12 h 00    ·    126 fichiers    ·    transfert interrompu",
                    ]
                    .iter()
                    .enumerate()
                    {
                        add(row(i), t.to_string(), selected == Some(i));
                    }
                    add(
                        Rect::new(40, 248, 720, 54),
                        "Restaurer dans le dossier TEST".into(),
                        self.inserted,
                    );
                    run = "Comparer et ouvrir";
                }
                Port | Link | Wires => {
                    let wires = self.task == Wires;
                    let top: &[&str] = match self.task {
                        Port => &["PC · cordon"],
                        Link => &["PC", "Serveur"],
                        _ => &["A · bleu", "B · vert", "C · or"],
                    };
                    for (i, t) in top.iter().enumerate() {
                        add(
                            Rect::new(80 + 228 * i as i32, 125, 179, 54),
                            t.to_string(),
                            selected == Some(i),
                        );
                    }
                    let sockets: &[&str] = if wires {
                        &["1 · or", "2 · vert", "3 · bleu"]
                    } else {
                        &[
                            "P1 · VLAN 10",
                            "P2 · VLAN 10",
                            "P3 · Invité",
                            "P4 · Réservé",
                        ]
                    };
                    for (i, t) in sockets.iter().enumerate() {
                        let x = if wires {
                            80 + 228 * i as i32
                        } else {
                            30 + 188 * i as i32
                        };
                        add(
                            Rect::new(x, 298, if wires { 179 } else { 174 }, 59),
                            t.to_string(),
                            self.cables.contains(&Some(i)),
                        );
                    }
                    run = if wires {
                        "Ouvrir la porte"
                    } else {
                        "Tester la liaison"
                    };
                }
                Ip4 | Ip6 | Routing => {
                    let (names, values) = self.config();
                    for i in 0..3 {
                        add(
                            Rect::new(40, 139 + i as i32 * 70, 720, 57),
                            format!("{}     ·     {}", names[i], values[i][self.fields[i]]),
                            self.fields[i] != 0,
                        );
                    }
                    run = "Appliquer";
                }
                _ => unreachable!(),
            }
            add(RUN, run.into(), false);
            add(
                RESET,
                if self.task == Wires {
                    "Désélectionner"
                } else {
                    "Recommencer"
                }
                .into(),
                false,
            );
        }
        buttons
    }
    fn config(&self) -> ([&'static str; 3], [[&'static str; 4]; 3]) {
        match self.task {
            Ip4 => (
                ["Masque", "Réseau", "Dernier hôte"],
                [
                    ["?", "255.255.0.0", "255.255.255.0", "255.255.255.255"],
                    ["?", "192.168.50.0", "192.168.50.42", "192.168.0.0"],
                    ["?", "192.168.50.255", "192.168.50.1", "192.168.50.254"],
                ],
            ),
            Ip6 => (
                ["Longueur", "Préfixe", "Réseau"],
                [
                    ["?", "32 bits", "64 bits", "128 bits"],
                    ["?", "/64", "/32", "/128"],
                    [
                        "?",
                        "2001:db8::/32",
                        "2001:db8:50:1::/64",
                        "2001:db8:50:1::42/64",
                    ],
                ],
            ),
            _ => (
                ["Équipement", "Passerelle", "Destination"],
                [
                    ["?", "Switch", "Routeur", "Point d’accès"],
                    ["?", "192.168.60.10", "192.168.50.42", "192.168.50.1"],
                    [
                        "?",
                        "192.168.60.0/24",
                        "192.168.50.0/24",
                        "192.168.60.10/32",
                    ],
                ],
            ),
        }
    }
    fn check(&self) -> Result<(), &'static str> {
        let error = match self.task {
            Ram if !self.inserted => "Insère une barrette avant le test.",
            Ram if self.selected != Some(1) => "Vérifie la génération et le format du support.",
            Ssd if self.order != [3, 1, 4, 0, 2] => {
                "Sauvegarde avant toute intervention. Retouche une étape pour la déplacer."
            }
            Disk if self.selected != Some(2) => "Repère l’alerte SMART et les erreurs de lecture.",
            Backup if self.sandbox.is_empty() => "Restaure une copie dans TEST avant de comparer.",
            Backup if !self.sandbox.iter().copied().eq(1..=128) => {
                "126 / 128 fichiers. Empreinte différente. Essaie la copie complète."
            }
            Port if !matches!(self.cables[0], Some(0 | 1)) => {
                "Choisis le cordon du PC puis un port du VLAN de l’atelier."
            }
            Link if !self.cables[..2].iter().all(|c| matches!(c, Some(0 | 1))) => {
                "Les deux appareils doivent être sur le VLAN 10."
            }
            Wires if self.cables != [Some(2), Some(1), Some(0)] => {
                "Relie les trois paires de même couleur."
            }
            Ip4 if self.fields != [2, 1, 3] => {
                "Avec /24, réserve le dernier octet aux hôtes. Écarte .0 et .255."
            }
            Ip6 if self.fields != [3, 1, 2] => {
                "Garde les quatre premiers groupes et mets les autres à zéro."
            }
            Routing if self.fields != [2, 3, 1] => {
                "La passerelle doit être sur le LAN du PC. Vise le réseau du serveur."
            }
            _ => return Ok(()),
        };
        Err(error)
    }
    pub fn handle(&mut self, action: Action, stay: &mut Stay) -> Event {
        use Action::*;
        use Event::{Close, Escort, StayHere, Unlock};
        if matches!(action, Back | PauseKey) {
            return Close;
        }
        if !matches!(action, Previous | Next | Click(..) | Space | Confirm) {
            return StayHere;
        }
        let controls = self.buttons();
        let len = controls.len();
        match action {
            Previous | Next => {
                self.cursor = (self.cursor + if action == Previous { len - 1 } else { 1 }) % len;
                return StayHere;
            }
            Click(x, y) => {
                let p = Rect::new(x, y, 1, 1);
                if QUIT.overlaps(p) {
                    return Close;
                }
                let Some(i) = controls.iter().position(|c| c.rect.overlaps(p)) else {
                    return StayHere;
                };
                self.cursor = i;
            }
            _ => (),
        }
        let i = self.cursor;
        if self.locked || matches!(self.task, Info(_) | Plan) {
            return Close;
        }
        if self.task == Guide {
            return if i == 0 { Escort } else { Close };
        }
        if self.won && i == 1 {
            return Close;
        }
        if self.won && self.task == Wires {
            return Unlock;
        }
        if self.won || i == len - 1 {
            *self = Self::new(self.task, self.title, stay.progress);
            return StayHere;
        }
        self.error = false;
        self.message = "";
        if i == len - 2 {
            match self.check() {
                Ok(()) => {
                    self.won = true;
                    self.cursor = 0;
                    stay.progress |= self.task.bit();
                }
                Err(e) => {
                    self.error = true;
                    self.message = e;
                }
            }
            return StayHere;
        }
        match self.task {
            Ram | Backup if i == len - 3 => {
                self.inserted = self.selected.is_some();
                if self.task == Backup {
                    self.sandbox.clear();
                    if let Some(copy) = self.selected {
                        let count = if copy == 0 { 128 } else { 126 };
                        self.sandbox.extend(1..=count);
                    }
                }
                self.message = match (self.task, self.selected) {
                    (_, None) => "Choisis d’abord un élément.",
                    (Backup, Some(0)) => "TEST · 128 fichiers restaurés. Vérifie leur contenu.",
                    (Backup, _) => "TEST · 126 fichiers restaurés. Vérifie leur contenu.",
                    _ => "Module en place dans le simulateur. Teste le démarrage.",
                };
            }
            Ram | Backup | Disk => {
                self.selected = Some(i);
                self.inserted = false;
                self.sandbox.clear();
            }
            Ssd => {
                if let Some(p) = self.order.iter().position(|&v| v == i) {
                    self.order.remove(p);
                } else {
                    self.order.push(i)
                }
            }
            Port | Link | Wires => {
                let n = match self.task {
                    Port => 1,
                    Link => 2,
                    _ => 3,
                };
                if i < n {
                    if self.task != Wires || self.cables[i].is_none() {
                        self.selected = Some(i);
                        self.cables[i] = None;
                    }
                } else if let Some(k) = self.selected {
                    let socket = i - n;
                    if self.cables.contains(&Some(socket)) || socket == 3 {
                        self.message = "Port occupé. Choisis une autre prise.";
                    } else if self.task == Wires && socket != 2 - k {
                        self.message = "Les couleurs doivent correspondre.";
                    } else {
                        self.cables[k] = Some(socket);
                        self.selected = None;
                        if self.task == Wires {
                            stay.progress |= 1 << (9 + k);
                        }
                    }
                } else {
                    self.message = "Choisis d’abord un connecteur en haut.";
                }
            }
            Ip4 | Ip6 | Routing => self.fields[i] = (self.fields[i] + 1) % 4,
            _ => unreachable!(),
        }
        StayHere
    }
}
