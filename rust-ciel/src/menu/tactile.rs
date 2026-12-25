use super::*;
use crate::world::V;

pub(super) fn item(i: usize) -> Rect {
    if i == 4 {
        Rect::new(44, 360, 712, 54)
    } else {
        Rect::new(
            44 + 362 * (i % 2) as i32,
            119 + 92 * (i / 2) as i32,
            350,
            80,
        )
    }
}

impl Menu<'_> {
    pub(super) fn touch_settings(&self, app: &App) {
        let opt = app.touch.options;
        self.text(44, 84, TITLE, INK, "Commandes");
        self.text(
            250,
            85,
            SMALL,
            MUTED,
            "Touche une carte pour changer sa valeur.",
        );
        let choices = [
            (
                "Mode tactile",
                if opt.enabled {
                    "Activé"
                } else {
                    "Désactivé"
                },
                "Portes, postes et glisser-déposer",
            ),
            (
                "Joystick et ABXY",
                if opt.visible { "Affichés" } else { "Masqués" },
                "Uniquement pendant la promenade",
            ),
            (
                "Taille",
                ["Petite", "Moyenne", "Grande"][opt.size],
                "Joystick et boutons ensemble",
            ),
            (
                "Opacité",
                ["35 %", "55 %", "75 %"][opt.opacity],
                "Transparence des commandes",
            ),
        ];
        for (i, (label, value, detail)) in choices.iter().enumerate() {
            let r = item(i);
            self.panel(if app.touch.cursor == i { FOCUS } else { BUTTON }, r);
            self.text(r.x + 18, r.y + 23, NORMAL, INK, label);
            self.text(
                r.x + r.w - 17 - self.width(NORMAL, value),
                r.y + 23,
                NORMAL,
                [23, 104, 101],
                value,
            );
            self.text(r.x + 18, r.y + 55, SMALL, MUTED, detail);
        }
        self.center(
            400,
            326,
            SMALL,
            BLUE,
            "A  Agir      B  Pause      X  Maintenir pour courir      Y  Plan ou aide",
        );
        self.panel(if app.touch.cursor == 4 { FOCUS } else { BUTTON }, item(4));
        self.center(400, 387, NORMAL, BLUE, "Touches et gestes   →");
        self.footer("Sans joystick, glisse sur la carte pour marcher.     ·     Les touches physiques restent actives.");
    }

    pub(super) fn circle(&self, V(x, y): V, r: i32, color: Color, alpha: u8) {
        self.disc.tint(color);
        self.disc.alpha(alpha);
        self.screen.draw(
            &self.disc,
            self.disc.1,
            Rect::new(x.round() as i32 - r, y.round() as i32 - r, 2 * r, 2 * r),
        );
    }
    pub(super) fn pad_overlay(&self, app: &App) {
        let options = app.touch.options;
        let base_pos = crate::touch::base(app.game.stay.zone);
        let r = options.radius();
        let a = options.alpha();
        let edge = [245, 252, 255];
        let base = [19, 48, 67];
        let active = [20, 113, 115];
        self.circle(base_pos, r, edge, a);
        self.circle(base_pos, r - 3, base, a);
        let thumb = base_pos + app.touch.direction() * (r as f32 * 0.52);
        self.circle(thumb, r * 2 / 5, edge, a.saturating_add(38));
        self.circle(thumb, r * 2 / 5 - 4, active, a);
        let r = options.key_radius();
        for (i, (pos, label)) in options.keys().iter().enumerate() {
            let down = app.touch.keys[i].is_some();
            self.circle(*pos, r, edge, a);
            self.circle(
                *pos,
                r - 2,
                if down || i == 0 { active } else { base },
                if down { 235 } else { a },
            );
            self.center(pos.0 as i32, pos.1 as i32, TITLE, [255; 3], label);
        }
    }
    pub(super) fn draw_carry(&self, app: &App) {
        if let Some(p) = app.touch.carried() {
            let x = (p.0 as i32).clamp(94, 706);
            let y = (p.1 as i32 - 60).clamp(74, 392);
            self.screen
                .fill(Rect::new(x - 88, y - 18, 176, 36), [19, 63, 76, 230]);
            self.center(x, y, SMALL, [255; 3], app.touch.drag_label());
            self.circle(p, 16, [255; 3], 220);
            self.circle(p, 12, [19, 119, 114], 200);
            self.circle(p, 5, [255; 3], 230);
        }
    }
}
