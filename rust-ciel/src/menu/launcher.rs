use super::*;
pub(super) const POWER: Rect = Rect::new(737, 4, 48, 46);
pub(super) fn item(i: usize) -> Rect {
    Rect::new(34, 126 + i as i32 * 96, 732, 84)
}
pub(super) fn file(i: usize) -> Rect {
    Rect::new(32, 115 + i as i32 * 80, 736, 69)
}
impl Menu<'_> {
    fn icon(&self, i: i32, x: i32, y: i32, size: i32, color: Color) {
        self.skin.tint(color);
        self.screen.draw(
            &self.skin,
            Rect::new(i * 56, 564, 56, 56),
            Rect::new(x - size / 2, y - size / 2, size, size),
        );
    }
    fn wallpaper(&self, i: usize, dst: Rect) {
        self.skin.tint([255; 3]);
        self.screen
            .draw(&self.skin, Rect::new(0, i as i32 * 188, 760, 188), dst);
    }
    pub(super) fn launcher(&self, app: &App) {
        let profile = app.profile();
        let name = profile.map_or("Hors ligne", |p| p.name.as_str());
        let size = if self.width(NORMAL, name) > 259 {
            SMALL
        } else {
            NORMAL
        };
        self.text(718 - self.width(size, name), 28, size, INK, name);
        self.icon(5, 761, 27, 34, MUTED);
        self.wallpaper(app.journal.theme, Rect::new(20, 59, 760, 188));
        let (place, label) = match profile {
            Some(p) => (p.stay.zone.map().name, "Reprendre"),
            None if app.profiles.is_empty() => ("La place des Tilleuls", "Créer un profil"),
            None => ("Sélectionne ta partie", "Choisir un profil"),
        };
        self.text(
            47,
            88,
            SMALL,
            [159, 233, 222],
            if profile.is_some() {
                "DERNIÈRE PARTIE"
            } else {
                "CONSOLE CIEL"
            },
        );
        self.text(46, 125, TITLE, [255; 3], "Caramiel");
        self.text(47, 158, NORMAL, [238, 243, 255], place);
        let (done, total) = progress(app);
        self.text(
            47,
            192,
            SMALL,
            [232, 244, 253],
            &format!(
                "{done} / {total} badges     ·     {} / 4 enquêtes",
                app.journal.medals.count_ones()
            ),
        );
        for i in 0..total {
            self.screen.fill(
                Rect::new(47 + i * 24, 211, 20, 7),
                if i < done {
                    [99, 237, 206, 255]
                } else {
                    [103, 124, 159, 255]
                },
            );
        }
        self.panel(PRIMARY, PLAY);
        self.center(205, 282, NORMAL, [255; 3], label);
        self.panel(BUTTON, HELP);
        self.center(589, 282, NORMAL, BLUE, "Où sont les ateliers ?    F1");
        for (i, title) in ["Enquêtes", "Jouer", "Profil", "Paramètres", "Boutique"]
            .iter()
            .enumerate()
        {
            let mut r = nav(i);
            let focus = app.menu == i;
            if focus {
                r.y -= 6 - (app.lift as i32 * app.lift as i32 / 14);
            }
            self.panel(if focus { FOCUS } else { BUTTON }, r);
            let color = [
                [119, 75, 183],
                [6, 122, 114],
                [46, 91, 157],
                [63, 85, 110],
                [172, 71, 55],
            ][i];
            self.icon(i as i32, r.x + 74, r.y + 28, 44, color);
            self.center(
                r.x + 74,
                r.y + 67,
                NORMAL,
                if focus { color } else { INK },
                title,
            );
            if focus {
                self.screen.fill(
                    Rect::new(r.x + 41, r.y + 84, 66, 4),
                    [color[0], color[1], color[2], 255],
                );
            }
        }
        self.footer(
            "← →   Choisir       A   Valider       Y   Aide       F11   Écran       B   Quitter",
        );
        if let Some(msg) = app.message {
            self.screen.fill(Rect::new(0, 440, 800, 40), BG);
            self.center(400, 460, SMALL, RED, msg);
        }
    }
    pub(super) fn shop(&self, app: &App) {
        self.text(36, 88, TITLE, INK, "Boutique");
        self.text(
            204,
            89,
            NORMAL,
            MUTED,
            "Fonds d’écran à débloquer en jouant",
        );
        for (i, (name, goal)) in [
            ("Lagon", "Inclus"),
            ("Crépuscule", "Gagne un badge"),
            ("Aurore", "Résous une enquête"),
        ]
        .iter()
        .enumerate()
        {
            let r = item(i);
            self.panel(if app.theme_cursor == i { FOCUS } else { BUTTON }, r);
            self.wallpaper(i, Rect::new(50, r.y + 12, 241, 60));
            self.text(314, r.y + 29, NORMAL, INK, name);
            self.text(314, r.y + 57, SMALL, MUTED, goal);
            self.center(
                656,
                r.y + 43,
                NORMAL,
                BLUE,
                if app.journal.theme == i {
                    "Actif"
                } else if app.theme_available(i) {
                    "Appliquer"
                } else {
                    "Verrouillé"
                },
            );
        }
        self.footer("↑ ↓   Parcourir       A   Appliquer le fond au profil       B   Retour");
    }
    pub(super) fn cases(&self, app: &App) {
        self.text(36, 86, TITLE, INK, "Journal d’enquête");
        self.text(
            510,
            88,
            SMALL,
            MUTED,
            &format!("{} / 4 dossiers résolus", app.journal.medals.count_ones()),
        );
        for (i, c) in crate::cases::CASES.iter().enumerate() {
            let (place, name) = (c.place, c.name);
            let r = file(i);
            self.panel(if app.folder == i { FOCUS } else { BUTTON }, r);
            self.text(52, r.y + 34, TITLE, BLUE, &format!("0{}", i + 1));
            self.text(115, r.y + 23, NORMAL, INK, name);
            self.text(115, r.y + 49, SMALL, MUTED, place);
            self.center(
                645,
                r.y + 34,
                NORMAL,
                BLUE,
                if app.journal.notes[i] != 0 {
                    "Reprendre  →"
                } else if app.journal.medals & (1 << i) != 0 {
                    "Rejouer  →"
                } else {
                    "Ouvrir  →"
                },
            );
        }
        self.footer("↑ ↓   Sélectionner        A   Ouvrir le dossier        B   Retour");
    }
}
impl Menu<'_> {
    pub(super) fn badges(&self, a: &App) {
        use Task::*;
        let bits = a.profile().map_or(0, |p| p.stay.progress);
        self.text(41, 88, TITLE, INK, "Badges des ateliers");
        for (i, (task, label)) in [
            (Ram, "Mémoire RAM"),
            (Video, "Affichage HDMI"),
            (Ssd, "Remplacement SSD"),
            (Disk, "Disque serveur"),
            (Backup, "Restauration"),
            (Port, "Port Ethernet"),
            (Repair, "Maintenance RJ45"),
            (Link, "Câblage réseau"),
            (Heading, "Titre HTML"),
            (WebLink, "Lien HTML"),
            (Ip4, "Labo IPv4"),
            (Ip6, "Labo IPv6"),
            (Routing, "Routage"),
        ]
        .iter()
        .enumerate()
        {
            let x = 40 + 365 * (i / 7) as i32;
            let y = 135 + 46 * (i % 7) as i32;
            let done = bits & task.bit() != 0;
            self.screen.fill(
                Rect::new(x, y - 14, 28, 28),
                if done {
                    [20, 128, 117, 255]
                } else {
                    [177, 190, 204, 255]
                },
            );
            if done {
                self.icon(6, x + 14, y, 26, [255; 3]);
            }
            self.text(x + 45, y, NORMAL, if done { INK } else { MUTED }, label);
        }
        self.footer("Les coches indiquent les badges obtenus.    ·    B   Retour au guide");
    }
    pub(super) fn manual(&self) {
        self.text(42, 86, TITLE, INK, "Touches et gestes");
        for (i, (a, b)) in [
            (
                "Se déplacer",
                "Flèches, ZQSD, stick gauche ou glisser sur la carte",
            ),
            (
                "Interagir",
                "Espace, A ou toucher l’action en haut de l’écran",
            ),
            ("Sprinter", "Maintenir Maj, L ou R en marchant"),
            (
                "Plan et pause",
                "Select en ville   ·   Échap, P, Start ou bouton Pause",
            ),
            (
                "Pointer",
                "Stick droit puis A pour cliquer. Croix pour masquer.",
            ),
            (
                "Clavier AZERTY",
                "Croix et A   ·   Y Maj   ·   X effacer   ·   Select valider",
            ),
            (
                "Journal",
                "Y affiche un indice au poste. B ferme le dossier.",
            ),
        ]
        .iter()
        .enumerate()
        {
            self.text(42, 137 + i as i32 * 45, SMALL, BLUE, a);
            self.text(216, 137 + i as i32 * 45, SMALL, INK, b);
        }
        self.footer("F11   Plein écran     ·     F1   Aide     ·     Échap   Retour");
    }
}
