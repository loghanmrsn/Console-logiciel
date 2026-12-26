//! Offline workbenches. Every control has one rectangle for drawing and hit testing.
use crate::{app::Action, platform::Rect, rooms::Stay};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Task {
    Ram,
    Video,
    Repair,
    Heading,
    WebLink,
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
        match self {
            Video => return 1 << 14,
            Repair => return 1 << 15,
            Heading => return 1 << 12,
            WebLink => return 1 << 13,
            _ => (),
        }
        MISSIONS
            .iter()
            .position(|&t| t == self)
            .map_or(0, |i| 1 << i)
    }
    pub fn brief(self) -> &'static str {
        match self {
            Heading => {
                "Nora · Fais de Bienvenue le titre principal de ma page avec deux balises h1."
            }
            WebLink => "Nora · Répare mon lien vers la section projets. Garde son texte.",
            Ram | Ssd => "",
            Repair=>"PC hors ligne. Repère la fiche libre, raccorde le PC au réseau Atelier et teste le serveur.",
            Video=>"Tour sans vidéo intégrée. Débranche la fiche, relie la carte graphique et règle la source.",
            Disk => {
                "Serveur arrêté, copie vérifiée. Repère le disque en panne avant de le retirer."
            }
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
            Routing => "PC 192.168.50.42/24 vers le réseau de 192.168.60.10/24 · Routeur local .1",
            Info(text) => text,
            Guide => "Bonjour ! Je peux vous accompagner jusqu’au couloir des ateliers.",
            Plan => "Boutiques au sud du bâtiment A. Maison du web designer au nord-est.",
        }
    }
    pub fn solution(self) -> &'static str {
        match self {
            Repair=>"Le câble fournit la liaison physique. Le DHCP attribue une adresse du réseau Atelier. Le ping confirme que le serveur répond. Un voyant allumé seul ne suffit pas.",
            Video=>"Le processeur de cette tour n’a pas de circuit vidéo. Seule la carte graphique émet un signal. La source sélectionnée doit correspondre à la prise utilisée sur le moniteur.",
            Ram=>"Les deux barrettes sont détectées. L’encoche indique le sens de pose et les loquets maintiennent les contacts en place.",
            Ssd=>"Le nouveau SSD est détecté. La copie vérifiée permet de retrouver le système et ses fichiers.",
            Heading=>"h1 désigne le titre principal de la page. Pour modifier sa taille, on utilise le style CSS. Le niveau du titre décrit la structure du contenu.",
            WebLink=>"La page atteint la section Projets. Le fragment après # doit reprendre exactement l’identifiant de la section.",
            Disk=>"Le ST-421 cumulait erreurs de lecture et alerte SMART. La baie 3 détecte son remplaçant. Il reste à restaurer les données depuis la copie vérifiée.",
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
#[derive(Clone, Copy, PartialEq)]
enum Drive {
    Fault,
    Empty,
    Installed,
}
// Single HDMI cable. Each end can occupy at most one socket.
pub struct DisplayLink {
    pub output: Option<usize>,
    pub input: Option<usize>,
    pub source: usize,
}
impl DisplayLink {
    fn move_plug(plug: &mut Option<usize>, socket: usize) -> Result<(), &'static str> {
        match *plug {
            None => *plug = Some(socket),
            Some(i) if i == socket => *plug = None,
            Some(_) => return Err("Retire d’abord la fiche surlignée de ce côté du câble."),
        }
        Ok(())
    }
    pub fn status(&self) -> Result<(), &'static str> {
        match (self.output, self.input) {
            (None, _) | (_, None) => Err("Câble ouvert. Branche les deux extrémités."),
            (Some(0), _) => Err("Sortie inactive sur cette carte mère. Repère la carte graphique."),
            (_, Some(port)) if port != self.source => {
                Err("Signal présent sur une autre entrée. Compare la fiche et la source.")
            }
            _ => Ok(()),
        }
    }
}
#[derive(Default)]
pub struct RepairState {
    pub held: bool,
    pub socket: Option<usize>,
    pub lease: bool,
}
impl RepairState {
    pub fn status(&self) -> &'static str {
        match (self.socket, self.lease) {
            (None, _) => "Pas de liaison",
            (Some(2), _) => "Port désactivé",
            (Some(0), true) => "192.168.10.42 /24",
            (Some(1), true) => "192.168.20.42 /24",
            _ => "Lien actif · sans IP",
        }
    }
    fn operate(&mut self, i: usize) -> Result<&'static str, &'static str> {
        match i {
            0 => {
                self.held = true;
                self.lease = false;
                self.socket = None;
                Ok("Fiche en main. Touche un port du commutateur.")
            }
            1..=3 if self.held => {
                self.socket = Some(i - 1);
                self.held = false;
                if i == 3 {
                    Err("Port coupé. Reprends la fiche et choisis un port actif.")
                } else {
                    Ok("Le voyant s’allume. Demande une adresse au serveur DHCP.")
                }
            }
            1..=3 => Err("Touche la fiche RJ45 pour la prendre ou la débrancher."),
            _ if matches!(self.socket, Some(0 | 1)) => {
                self.lease = true;
                Ok("Adresse reçue. Compare le réseau à celui du serveur, puis envoie un ping.")
            }
            _ => Err("Aucun lien physique. Vérifie le câble et le voyant du port."),
        }
    }
    fn ping(&self) -> Result<(), &'static str> {
        match (self.socket, self.lease) {
            (None, _) => Err("Fiche débranchée. Sélectionne le connecteur RJ45."),
            (Some(2), _) => Err("Le port est désactivé. Reprends la fiche."),
            (_, false) => Err("Pas encore d’adresse IP. Lance le DHCP."),
            (Some(0), true) => Ok(()),
            _ => Err("Réseau invité isolé. Reprends la fiche et change de port."),
        }
    }
}
pub struct Activity {
    pub repair: RepairState,
    pub first_badge: bool,
    pub display: DisplayLink,
    drive: Drive,
    spare: bool,
    pub(crate) plan: crate::menu::plan::Plan,
    pub task: Task,
    pub title: &'static str,
    pub cursor: usize,
    pub won: bool,
    pub message: &'static str,
    pub error: bool,
    selected: Option<usize>,
    pub bench: Option<crate::bench::Bench>,
    pub editor: Option<crate::editor::Editor>,
    // Mock file identifiers. The simulation never accesses user files.
    sandbox: Vec<u8>,
    pub cables: [Option<usize>; 3],
    fields: [usize; 3],
    pub path: Option<[Option<usize>; 2]>,
    pub locked: bool,
}
impl Activity {
    pub fn spare_available(&self) -> bool {
        self.drive == Drive::Empty
    }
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
            plan: Default::default(),
            cursor: 0,
            won: false,
            message: "",
            error: false,
            selected: None,
            display: DisplayLink {
                output: Some(0),
                input: Some(1),
                source: 0,
            },
            repair: RepairState::default(),
            first_badge: false,
            drive: Drive::Fault,
            spare: false,
            bench: matches!(task, Ram | Ssd).then(|| crate::bench::Bench::new(task == Ssd)),
            editor: matches!(task, Heading | WebLink)
                .then(|| crate::editor::Editor::new(task == WebLink)),
            sandbox: Vec::new(),
            cables,
            fields: [0; 3],
            path: None,
            locked,
        }
    }
    pub fn nodes(&self) -> [&'static str; 4] {
        match self.task {
            Ip6 => [
                "Switch local",
                "Routeur",
                "2001:db8:50:2::7",
                "2001:db8:50:1::7",
            ],
            _ => ["Switch local", "Routeur", "192.168.60.10", "192.168.50.254"],
        }
    }

    pub fn description(&self) -> &'static str {
        if self.path.is_some() && !self.won {
            return match self.task {
                Ip4=>"Depuis .42/24, trace le trajet vers le dernier hôte du LAN, puis envoie un ping.",
                Ip6=>"Depuis 2001:db8:50:1::42/64, joins le poste ::7 du même réseau, puis teste.",
                _=>"Depuis 192.168.50.42/24, joins le serveur 192.168.60.10 via la passerelle.",
            };
        }
        if self.task == Disk && !self.won && self.drive != Drive::Fault {
            return if self.drive == Drive::Installed {
                "Le disque neuf est en place. Redémarre pour vérifier son état."
            } else if self.spare {
                "Touche la baie libre pour insérer le disque sélectionné."
            } else {
                "Le disque en panne est retiré. Prends le disque de rechange."
            };
        }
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
            let run = match self.task {
                Ram | Ssd | Heading | WebLink => return buttons,
                Repair => {
                    add(
                        Rect::new(48, 244, 213, 53),
                        if self.repair.socket.is_some() {
                            "Retirer la fiche"
                        } else if self.repair.held {
                            "Fiche en main"
                        } else {
                            "Fiche RJ45"
                        }
                        .into(),
                        self.repair.held,
                    );
                    for (i, name) in ["P1 · Atelier", "P2 · Invités", "P3 · Coupé"]
                        .into_iter()
                        .enumerate()
                    {
                        add(
                            Rect::new(540, 153 + i as i32 * 67, 207, 54),
                            name.into(),
                            self.repair.socket == Some(i),
                        );
                    }
                    add(
                        Rect::new(48, 310, 213, 54),
                        "Demander DHCP".into(),
                        self.repair.lease,
                    );
                    "Ping 192.168.10.5"
                }
                Video => {
                    let v = &self.display;
                    for (i, t) in ["Carte mère", "Carte graphique", "HDMI 1", "HDMI 2"]
                        .into_iter()
                        .enumerate()
                    {
                        let side = i / 2;
                        add(
                            Rect::new(44 + 470 * side as i32, 196 + 65 * (i % 2) as i32, 242, 54),
                            t.into(),
                            [v.output, v.input][side] == Some(i % 2),
                        );
                    }
                    add(
                        Rect::new(428, 323, 330, 48),
                        format!("Source   ·   HDMI {}", v.source + 1),
                        true,
                    );
                    "Tester l’affichage"
                }
                Disk => {
                    for (i, t) in [
                        "01     ST-408     32 °C        0 erreur          SMART  OK",
                        "02     ST-417     36 °C        0 erreur          SMART  OK",
                        match self.drive {
                            Drive::Fault => {
                                "03     ST-421     35 °C      86 erreurs        SMART  ALERTE"
                            }
                            Drive::Empty => "03      [     Baie libre     ]",
                            Drive::Installed => {
                                "03     ST-512      Inséré     ·     Diagnostic en attente"
                            }
                        },
                        "04     ST-430     38 °C        0 erreur          SMART  OK",
                    ]
                    .iter()
                    .enumerate()
                    {
                        add(row(i), t.to_string(), selected == Some(i));
                    }
                    if self.drive == Drive::Empty {
                        add(
                            Rect::new(40, 327, 720, 46),
                            "Disque de rechange    /    ST-512".into(),
                            self.spare,
                        );
                    }
                    match self.drive {
                        Drive::Fault => "Isoler et retirer",
                        Drive::Empty => "Vérifier la baie",
                        Drive::Installed => "Lancer le diagnostic",
                    }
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
                        !self.sandbox.is_empty(),
                    );
                    "Comparer et ouvrir"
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
                    if wires {
                        "Ouvrir la porte"
                    } else {
                        "Tester la liaison"
                    }
                }
                Ip4 | Ip6 | Routing if self.path.is_some() => {
                    for (i, node) in self.nodes().into_iter().enumerate() {
                        let row = (i / 2) as i32;
                        add(
                            Rect::new(167 + (i % 2) as i32 * 298, 167 + row * 116, 282, 58),
                            node.into(),
                            self.path.unwrap()[row as usize] == Some(i),
                        );
                    }
                    "Envoyer un ping"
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
                    "Appliquer"
                }
                _ => unreachable!(),
            };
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
                ["Adresse entière", "Préfixe", "Réseau"],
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
        if let Some([hop, host]) = self.path {
            let remote = self.task == Routing;
            return match (hop, host) {
                (None, _) | (_, None) => Err("Relie le PC à un équipement puis à une destination."),
                (Some(0), _) if remote => {
                    Err("Hors du LAN. Le switch seul ne route pas entre les deux réseaux.")
                }
                (Some(1), _) if !remote => {
                    Err("Sur le même réseau, utilise le switch local sans passerelle.")
                }
                (_, Some(2)) if !remote => {
                    Err("Ce poste est sur un autre réseau. Compare les préfixes.")
                }
                (_, Some(3)) if remote => {
                    Err("Ce poste est local. Cible le serveur du réseau 192.168.60.0/24.")
                }
                _ => Ok(()),
            };
        }
        let error = match self.task {
            Repair => return self.repair.ping(),
            Video => return self.display.status(),
            Disk if self.drive != Drive::Installed => {
                "Repère l’alerte SMART et les erreurs de lecture."
            }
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
        let editing = self.editor.is_some() && !self.won;
        if action == Back
            || (action == PauseKey && !editing)
            || matches!(action,Click(x,y) if QUIT.overlaps(Rect::new(x,y,1,1)))
        {
            return Close;
        }
        if !self.won {
            let result = if let Some(b) = &mut self.bench {
                let controls = b.controls();
                let len = controls.len();
                match action {
                    Previous | Next => {
                        self.cursor =
                            (self.cursor + if action == Previous { len - 1 } else { 1 }) % len;
                        return StayHere;
                    }
                    Click(x, y) => {
                        let Some(i) = controls
                            .iter()
                            .position(|g| g.hit().overlaps(Rect::new(x, y, 1, 1)))
                        else {
                            return StayHere;
                        };
                        self.cursor = i;
                    }
                    Confirm | Space => (),
                    _ => return StayHere,
                }
                let outcome = b.apply(controls[self.cursor]).map(|_| b.booted);
                self.cursor = self.cursor.min(b.controls().len() - 1);
                Some(outcome)
            } else if let Some(editor) = &mut self.editor {
                // SDL sends both keydown and text input for Space, including the
                // Space that opened the editor. Accept the keydown only.
                match action {
                    Text(' ') | PauseKey | Next | Previous => return StayHere,
                    Space => Some(editor.handle(Text(' '))),
                    _ => Some(editor.handle(action)),
                }
            } else {
                None
            };
            if let Some(r) = result {
                self.error = r.is_err();
                self.message = r.err().unwrap_or("");
                if r == Ok(true) {
                    self.cursor = 0;
                    self.first_badge = self.task.bit() != 0 && stay.progress & self.task.bit() == 0;
                    self.won = true;
                    stay.progress |= self.task.bit();
                }
                return StayHere;
            }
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
            if self.task == Disk && self.drive != Drive::Installed {
                if self.drive == Drive::Empty {
                    self.error = true;
                    self.message = "Installe le disque de rechange avant le test.";
                } else if self.selected == Some(2) {
                    self.drive = Drive::Empty;
                    self.selected = None;
                    self.cursor = 4;
                } else {
                    self.error = true;
                    self.message = "Vérifie les erreurs de lecture et l’alerte SMART.";
                }
                return StayHere;
            }
            match self.check() {
                Ok(()) if matches!(self.task, Ip4 | Ip6 | Routing) && self.path.is_none() => {
                    self.path = Some([None; 2]);
                    self.cursor = 0;
                    self.message = "Configuration appliquée. Choisis un équipement et une cible.";
                }
                Ok(()) => {
                    self.first_badge = self.task.bit() != 0 && stay.progress & self.task.bit() == 0;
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
            Repair => match self.repair.operate(i) {
                Ok(msg) => self.message = msg,
                Err(msg) => {
                    self.error = true;
                    self.message = msg;
                }
            },
            Video => {
                let v = &mut self.display;
                let result = match i {
                    0 | 1 => DisplayLink::move_plug(&mut v.output, i),
                    2 | 3 => DisplayLink::move_plug(&mut v.input, i - 2),
                    _ => {
                        v.source ^= 1;
                        Ok(())
                    }
                };
                match result {
                    Err(msg) => {
                        self.error = true;
                        self.message = msg;
                    }
                    Ok(()) => {
                        self.message = v
                            .status()
                            .err()
                            .unwrap_or("Image reçue. Lance le test pour valider.");
                    }
                }
            }
            Backup if i == len - 3 => {
                self.sandbox.clear();
                if let Some(copy) = self.selected {
                    let count = if copy == 0 { 128 } else { 126 };
                    self.sandbox.extend(1..=count);
                }
                self.message = match self.selected {
                    None => "Choisis d’abord une copie.",
                    Some(0) => "TEST · 128 fichiers restaurés. Vérifie leur contenu.",
                    _ => "TEST · 126 fichiers restaurés. Vérifie leur contenu.",
                };
            }
            Disk if self.drive == Drive::Empty => {
                if i == 4 {
                    self.spare = true;
                } else if self.spare && i == 2 {
                    self.drive = Drive::Installed;
                    self.selected = Some(2);
                    self.spare = false;
                } else {
                    self.error = true;
                    self.message = if i != 2 {
                        "Baie occupée. Conserve les disques sains."
                    } else {
                        "Prends le disque de rechange."
                    };
                }
            }
            Disk if self.drive == Drive::Installed => {
                self.message = "Lance le diagnostic de la baie 03.";
            }
            Backup | Disk => {
                self.message=match (self.task,i){
                    (Disk,2)=>"Alerte SMART et erreurs de lecture. Isole la baie avant de remplacer le disque.",
                    (Disk,_)=>"Aucune alerte SMART. Compare le nombre d’erreurs avec les autres disques.",
                    _=>"Copie choisie. Restaure dans TEST pour vérifier les fichiers sans écraser les originaux.",
                };
                self.selected = Some(i);
                self.sandbox.clear();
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
                        self.message = if self.task == Wires {
                            "Connexion correcte."
                        } else if socket == 2 {
                            "Voyant orange. Le port invité est isolé du réseau Atelier."
                        } else {
                            "Voyant vert. Teste la communication quand les liaisons sont prêtes."
                        };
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
            Ip4 | Ip6 | Routing if self.path.is_some() => {
                let path = self.path.as_mut().unwrap();
                path[i / 2] = Some(i);
                self.message = if path.contains(&None) {
                    "Circuit ouvert. Relie le second segment."
                } else {
                    "Trajet prêt. Teste le retour du paquet."
                };
            }
            Ip4 | Ip6 | Routing => self.fields[i] = (self.fields[i] + 1) % 4,
            _ => unreachable!(),
        }
        StayHere
    }
}
