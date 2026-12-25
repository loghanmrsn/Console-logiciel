use super::*;
use crate::{
    activities::{Task::*, QUIT},
    rooms::{Interaction, Zone::*},
    world::V,
};

const TEAL: [u8; 4] = [36, 79, 85, 255];
const GOLD: [u8; 4] = [238, 190, 103, 255];

fn district(V(x, y): V) -> &'static str {
    match (x, y) {
        (..1900., ..820.) => "Quartier du Ritz",
        (..1900., ..1490.) => "Passage CIEL",
        (..1900., ..2230.) => "Rue du marché",
        (..1900., _) => "Les terrasses",
        (3750.0.., ..690.) => "Les villas",
        (..3500., ..970.) => "Louise Michel",
        (3440.0.., ..1140.) => "Studio web",
        (3340.0.., ..2200.) => "Rue des Arts",
        (_, 2350.0..) => "Place de la mairie",
        _ => "Place des Tilleuls",
    }
}

impl Menu<'_> {
    pub(super) fn paragraph(&self, text: &str, mut y: i32, size: i32, color: Color) {
        let mut line = String::new();
        for word in text.split_whitespace() {
            if self.width(size, &line) + self.width(size, word) > 708 {
                self.text(42, y, size, color, &line);
                line.clear();
                y += 31;
            }
            line.push_str(word);
            line.push(' ');
        }
        self.text(42, y, size, color, &line);
    }
    pub(super) fn hud(&self, app: &App) {
        let g = &app.game;
        let zone = g.stay.zone;
        let spot = g.nearby();
        let m = zone.map();
        let camera = g.camera(772, 390);
        let s = self.screen;
        let view = Rect::new(14, 54, 772, 386);
        s.clip(Some(&view));
        for pt in zone.spots() {
            let V(dx, dy) = (pt.at - camera) * m.zoom;
            let (x, y) = (400 + dx.round() as i32, 249 + dy.round() as i32);
            if !(-70..870).contains(&x) || !(32..450).contains(&y) {
                continue;
            }
            if spot.as_ref() == Some(pt) && zone == School {
                continue;
            }
            let label = match pt.interaction {
                Interaction::Start(t) if t.bit() != 0 && g.stay.progress & t.bit() != 0 => "Validé",
                Interaction::Start(Guide) => "Surveillante",
                Interaction::Start(_) => pt.label,
                Interaction::Travel(..) => continue,
            };
            let width = self.width(SMALL, label) + 24;
            let top = if matches!(zone, School | Web) {
                y - 134
            } else {
                y - 66
            };
            let V(px, py) = (g.pos - camera) * m.zoom;
            if Rect::new(x - width / 2, top, width, 33).overlaps(Rect::new(
                378 + px as i32,
                207 + py as i32,
                44,
                44,
            )) {
                continue;
            }
            s.fill(Rect::new(x - width / 2, top, width, 28), TEAL);
            s.fill(Rect::new(x - 5, top + 28, 10, 5), GOLD);
            self.center(x, top + 14, SMALL, [255; 3], label);
        }
        s.clip(None);
        let title = hud_rect(app, Rect::new(26, 68, 186, 42));
        self.panel(BUTTON, title);
        let location = if zone == Place {
            self.mini(g.pos);
            district(g.pos)
        } else {
            m.name
        };
        self.center(119, title.y + 21, SMALL, INK, location);
        let pause = hud_rect(app, PAUSE);
        self.panel(BUTTON, pause);
        self.center(716, pause.y + 21, SMALL, INK, "Pause · P");
        if let Some(p) = spot {
            let interact = hud_rect(app, INTERACT);
            self.panel(PRIMARY, interact);
            let label = match p.interaction {
                Interaction::Start(t) if app.investigating(t) => "Enquête   ·   Examiner",
                _ => p.label,
            };
            self.center(400, interact.y + 25, NORMAL, [255; 3], label);
            if let Interaction::Travel(target, ..) = p.interaction {
                if zone == Place {
                    self.footer(&format!(
                        "{}     ·     Espace ou bouton pour entrer",
                        if target == Web {
                            "Maison du web designer"
                        } else {
                            target.map().name
                        }
                    ));
                    return;
                }
            }
        }
        let hint=match zone{
            Place if app.virtual_pad()=>"A  Agir     B  Pause     X  Courir     Y  Plan     ·     Touche une porte à proximité",
            Place if app.touch.options.enabled=>"Glisse pour marcher     ·     Approche-toi puis touche une porte",
            Place=>"Flèches / ZQSD  Marcher   Maj  Sprint   Espace  Entrer   F1  Plan   Échap  Pause",
            School=>"Parle à la surveillante près du bureau ↑     ·     Espace     ·     Sortie ↓",
            Passage=>"← Accueil      ↑ CIEL, 2TNE, FED      ↓ Réunion, Cyber      Espace  Entrer",
            Workshop=>"← City CIEL     ·     Espace  Examiner     ·     Sortie au sud ↓",
            Cyber=>"Couloir à droite →     ·     Espace  Examiner     ·     Accueil ↓",
            Corridor=>"Porte sécurisée sur la droite →     ·     Salle cyber ↓",
            Lab=>"Tableau ↑     ·     IPv4 à gauche, IPv6 au centre, routage à droite     ·     Sortie ↓",
            Web=>"Nora, web designer   ·   Titre à gauche   ·   Lien à droite   ·   Sortie ↓",
            Hardware=>"RAM à gauche   ·   Écran noir au centre   ·   SSD à droite   ·   Sortie ↓",
            Storage=>"Disques à gauche   ·   Restauration à droite   ·   Sortie ↓",
            Ethernet=>"Port à gauche   ·   Maintenance au centre   ·   Câblage à droite   ·   Sortie ↓",
            Hall=>"Hôtel Ritz     ·     Visite libre     ·     Sortie au sud du tapis ↓",
            A=>"Façade sud dans la ville pour les boutiques CIEL     ·     Sortie en bas à gauche",
            _=>"Espace ou bouton pour agir      ·      Sortie au sud ↓      ·      Échap  Pause",
        };
        self.footer(hint);
    }
    pub(super) fn activity(&self, d: &Activity, app: &App) {
        let s = self.screen;
        s.fill(Rect::new(0, 0, 800, 69), TEAL);
        s.fill(Rect::new(0, 69, 800, 3), GOLD);
        self.text(
            30,
            19,
            SMALL,
            [250, 214, 155],
            match d.task {
                Ram => "Vendeur   /   Kit compatible fourni · 2 × 8 Go",
                Ssd => "Vendeur   /   SSD 1 To fourni · Sauvegarde vérifiée",
                Heading | WebLink => "Nora   /   Web designer",
                Plan => district(app.game.pos),
                _ => app.game.stay.zone.map().name,
            },
        );
        self.text(
            30,
            46,
            TITLE,
            [255; 3],
            if d.won && d.first_badge {
                "Mission réussie   ·   +1 badge"
            } else if d.won && d.task.bit() != 0 {
                "Réussite   ·   Badge déjà obtenu"
            } else if d.won {
                "Mission réussie"
            } else {
                d.title
            },
        );
        self.panel(BUTTON, QUIT);
        self.center(711, 35, NORMAL, INK, "Quitter");
        if d.task == Plan {
            return self.plan(d, app);
        }
        if let Some(b) = &d.bench {
            self.tower(d, b);
            if !d.won {
                return;
            }
        } else if let Some(e) = &d.editor {
            self.web(d, e);
            if !d.won {
                return;
            }
        } else if d.won || matches!(d.task, Guide | Info(_)) || d.locked {
            self.panel(CARD, Rect::new(20, 93, 760, 270));
            self.paragraph(d.description(), 137, NORMAL, INK);
            if d.won {
                let result = match d.task {
                    Repair => "192.168.10.5    /    4 réponses sur 4    ·    Liaison rétablie",
                    Port | Link => "VLAN 10    /    PC connecté au serveur",
                    Video => "Bureau affiché    /    Signal HDMI stable    ·    800 × 480",
                    Disk => "Baie 03    /    ST-512    ·    SMART OK    ·    0 erreur",
                    Backup => "TEST    /    128 fichiers sur 128    ·    Copie lisible",
                    Ip4 | Ip6 | Routing => {
                        "City CIEL    /    Ping reçu    ·    Réponse de la cible"
                    }
                    Wires => "Accès autorisé    /    Porte ouverte",
                    _ => "",
                };
                s.fill(Rect::new(42, 275, 715, 62), TEAL);
                s.fill(Rect::new(62, 299, 14, 14), [102, 239, 181, 255]);
                self.text(99, 306, NORMAL, [255; 3], result);
            }
        } else {
            self.center(400, 93, SMALL, INK, d.description());
        }
        let mut buttons = d.buttons();
        if d.won && app.investigating(d.task) {
            buttons.truncate(1);
            buttons[0].text = "Ouvrir le rapport".into();
        }
        if d.task == Repair && !d.won {
            let r = &d.repair;
            self.panel(CARD, Rect::new(25, 126, 259, 248));
            self.center(154, 151, NORMAL, INK, "PC de maintenance");
            s.fill(Rect::new(46, 174, 217, 54), TEAL);
            self.center(154, 201, NORMAL, [255; 3], r.status());
            s.fill(Rect::new(482, 117, 292, 248), TEAL);
            self.center(628, 135, SMALL, [255; 3], "SWITCH ETHERNET");
            for i in 0..3 {
                let y = 180 + 67 * i;
                let lit = r.socket == Some(i as usize) && i != 2;
                s.fill(Rect::new(492, y - 14, 35, 28), [12, 29, 44, 255]);
                s.fill(
                    Rect::new(505, y - 23, 14, 7),
                    if lit {
                        [115, 249, 170, 255]
                    } else {
                        [154, 166, 172, 255]
                    },
                );
            }
            let (end, y) = r.socket.map_or(
                (
                    if r.held { 450 } else { 383 },
                    if r.held { 215 } else { 302 },
                ),
                |i| (517, 180 + 67 * i as i32),
            );
            let blue = [42, 106, 167, 255];
            s.fill(Rect::new(260, 265, 54, 10), blue);
            s.fill(
                Rect::new(304, y.min(270) - 5, 10, (y - 270).abs() + 10),
                blue,
            );
            s.fill(Rect::new(304, y - 5, end - 304, 10), blue);
            s.fill(
                Rect::new(end - 42, y - 12, 44, 24),
                if r.held { GOLD } else { [89, 120, 139, 255] },
            );
            for i in 0..4 {
                s.fill(
                    Rect::new(end - 12, y - 10 + 6 * i, 12, 3),
                    [251, 212, 111, 255],
                );
            }
            self.center(
                381,
                349,
                SMALL,
                BLUE,
                if r.held {
                    "Choisis le port"
                } else if r.socket.is_none() {
                    "Câble libre"
                } else {
                    "Câble branché"
                },
            );
        }
        if d.task == Video && !d.won {
            let v = &d.display;
            let live = v.status().is_ok();
            self.panel(CARD, Rect::new(26, 121, 278, 202));
            self.center(165, 156, NORMAL, INK, "Sorties de la tour");
            s.fill(Rect::new(496, 121, 278, 200), TEAL);
            s.fill(
                Rect::new(513, 132, 244, 52),
                if live {
                    [36, 132, 110, 255]
                } else {
                    [24, 38, 53, 255]
                },
            );
            self.center(
                635,
                158,
                NORMAL,
                [255; 3],
                if live { "Bienvenue" } else { "Aucun signal" },
            );
            let color = if live {
                [30, 136, 104, 255]
            } else {
                [153, 99, 53, 255]
            };
            let y = |port: Option<usize>| port.map_or(254, |i| 223 + 65 * i as i32);
            let (a, b) = (y(v.output), y(v.input));
            self.center(400, 179, SMALL, BLUE, "HDMI");
            for (x, w, t) in [
                (if v.output.is_some() { 286 } else { 345 }, 400, a),
                (400, if v.input.is_some() { 514 } else { 455 }, b),
            ] {
                s.fill(Rect::new(x, t - 4, w - x, 8), color);
            }
            s.fill(Rect::new(396, a.min(b) - 4, 8, (a - b).abs() + 8), color);
            self.text(44, 349, SMALL, MUTED, "Bleu foncé   ·   fiche branchée");
        }
        if let Some(path) = d.path.filter(|_| !d.won) {
            self.text(42, 137, SMALL, BLUE, "PC  →  Équipement  →  Destination");
            for (i, label) in ["Relais", "Cible"].iter().enumerate() {
                let y = 196 + 116 * i as i32;
                self.text(46, y, NORMAL, INK, label);
                if let Some(node) = path[i] {
                    let x = 308 + 298 * (node % 2) as i32;
                    s.fill(Rect::new(x - 3, y - 47, 6, 20), TEAL);
                    if i == 1 {
                        if let Some(prev) = path[0] {
                            let a = 308 + 298 * prev as i32;
                            s.fill(Rect::new(a - 3, y - 90, 6, 47), TEAL);
                            s.fill(Rect::new(a.min(x) - 3, y - 49, (x - a).abs() + 6, 6), TEAL);
                        }
                    }
                }
            }
        }

        if !d.won && matches!(d.task, Port | Link | Wires) {
            let n = match d.task {
                Port => 1,
                Link => 2,
                _ => 3,
            };
            if d.task != Wires {
                s.fill(Rect::new(21, 253, 758, 113), TEAL);
                self.text(599, 275, SMALL, [255; 3], "ETHERNET");
                for socket in 0..4 {
                    let lit = d.cables.contains(&Some(socket));
                    let color = if !lit {
                        [135, 155, 161, 255]
                    } else if socket == 2 {
                        GOLD
                    } else {
                        [91, 239, 153, 255]
                    };
                    s.fill(Rect::new(181 + 188 * socket as i32, 270, 14, 12), color);
                }
            }
            for (i, cable) in d.cables.iter().enumerate() {
                if let Some(socket) = cable {
                    let a = buttons[i].rect;
                    let b = buttons[n + socket].rect;
                    let x = a.x + a.w / 2;
                    let end = b.x + b.w / 2;
                    let y = 200 + i as i32 * 19;
                    let color = [
                        [49, 112, 180, 255],
                        [43, 143, 105, 255],
                        [204, 143, 46, 255],
                    ][i];
                    s.fill(Rect::new(x - 3, 175, 6, y - 172), color);
                    s.fill(
                        Rect::new(x.min(end) - 3, y - 3, (x - end).abs() + 6, 6),
                        color,
                    );
                    s.fill(Rect::new(end - 3, y, 6, 305 - y), color);
                }
            }
        }
        for (i, b) in buttons.iter().enumerate() {
            let r = b.rect;
            let focus = d.cursor == i;
            self.panel(
                if b.active {
                    PRIMARY
                } else if focus {
                    FOCUS
                } else {
                    BUTTON
                },
                r,
            );
            if focus {
                s.fill(
                    Rect::new(r.x + 8, r.y + 10, 5, r.h - 20),
                    [211, 151, 62, 255],
                );
            }
            let size = if self.width(NORMAL, &b.text) > r.w - 36 {
                SMALL
            } else {
                NORMAL
            };
            self.center(
                r.x + r.w / 2,
                r.y + r.h / 2,
                size,
                if b.active { [255; 3] } else { INK },
                &b.text,
            );
        }
        if d.message.is_empty() {
            self.footer(
                "Flèches  Choisir     ·     Espace ou Entrée  Valider     ·     Échap  Retour",
            );
        } else {
            self.center(400, 460, SMALL, if d.error { RED } else { BLUE }, d.message);
        }
    }
}
