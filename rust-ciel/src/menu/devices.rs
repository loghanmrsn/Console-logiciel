use super::*;
impl Menu<'_> {
    pub(super) fn devices(&self, app: &App) {
        let pad = self.screen.pad.borrow();
        self.text(32, 82, TITLE, INK, "Test des commandes");
        self.text(
            32,
            113,
            SMALL,
            BLUE,
            if pad.connected() {
                "Manette USB connectée"
            } else {
                "Manette USB absente"
            },
        );
        self.text(302, 113, SMALL, MUTED, pad.controls.status());
        for (i, name) in crate::controls::NAMES.iter().enumerate() {
            let r = Rect::new(32 + (i % 8) as i32 * 93, 134 + (i / 8) as i32 * 53, 85, 46);
            let held = pad.held & (1 << i) != 0;
            self.panel(if held { PRIMARY } else { BUTTON }, r);
            self.center(
                r.x + 42,
                r.y + 23,
                SMALL,
                if held { [255; 3] } else { INK },
                name,
            );
        }
        for (i, label) in ["Gauche", "Droit"].iter().enumerate() {
            let x = 32 + i as i32 * 372;
            self.panel(CARD, Rect::new(x, 250, 362, 128));
            self.text(x + 18, 273, NORMAL, INK, label);
            for j in 0..2 {
                let axis = pad.axes[2 * i + j] as i32;
                let raw = pad.controls.raw[2 * i + j].map_or("-".to_owned(), |v| v.to_string());
                let y = 302 + j as i32 * 42;
                self.text(
                    x + 18,
                    y,
                    SMALL,
                    BLUE,
                    &format!(
                        "{}  {} %",
                        if j == 0 { "X" } else { "Y" },
                        axis * 100 / 32767
                    ),
                );
                self.screen
                    .fill(Rect::new(x + 114, y - 4, 120, 8), [194, 214, 220, 255]);
                self.screen.fill(
                    Rect::new(x + 171 + axis * 58 / 32767, y - 10, 6, 20),
                    [33, 119, 113, 255],
                );
                self.text(x + 248, y, SMALL, MUTED, &format!("ADC {raw}"));
            }
        }
        self.center(400, 409, NORMAL, BLUE, app.feedback);
        self.footer("Retour    ·    Échap ou Start + Select    ·    ADC brut sur 1023");
    }
}
