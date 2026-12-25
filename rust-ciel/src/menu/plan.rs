//! Navigation is a paused view. Markers use the same feet positions as doors.
//! Index zero always means Caramiel, even if a door is under the player.
use super::*;
use crate::{
    activities::QUIT,
    rooms::{Zone::*, ENTRANCES},
    world::V,
};
const CITY: Rect = Rect::new(18, 86, 510, 345);
const PREV: Rect = Rect::new(546, 239, 111, 51);
const NEXT: Rect = Rect::new(667, 239, 111, 51);
const ZOOM: Rect = Rect::new(546, 300, 232, 54);
const HOME: Rect = Rect::new(546, 364, 232, 54);
const MARK: [u8; 3] = [16, 71, 81];
const ME: [u8; 3] = [193, 51, 61];
const QUEST: [u8; 3] = [255, 197, 68];
#[derive(Default)]
pub(crate) struct Plan {
    selected: usize,
    zoom: bool,
}
pub(crate) fn mini_rect(V(x, y): V) -> Rect {
    if x > 4250. && y < 285. {
        PLAN.moved(26, 120)
    } else {
        PLAN
    }
}

fn destination(zone: Zone) -> Option<&'static str> {
    match zone {
        Hardware => Some("RAM, SSD et écran"),
        Ethernet => Some("Câblage et réseau"),
        Storage => Some("Disques et sauvegarde"),
        School => Some("City CIEL et routage"),
        Web => Some("HTML, CSS et liens"),
        _ => None,
    }
}

fn project(V(x, y): V, area: Rect) -> V {
    let V(w, h) = Place.map().size;
    V(
        area.x as f32 + x / w * area.w as f32,
        area.y as f32 + y / h * area.h as f32,
    )
}
impl Plan {
    fn focus(&self, player: V) -> V {
        if self.selected == 0 {
            player
        } else {
            ENTRANCES[self.selected - 1].outside
        }
    }
    fn area(&self, player: V) -> Rect {
        if !self.zoom {
            return CITY;
        }
        let mut a = Rect::new(0, 0, CITY.w * 2, CITY.h * 2);
        let V(x, y) = project(self.focus(player), a);
        a.x = CITY.x - (x.round() as i32 - CITY.w / 2).clamp(0, CITY.w);
        a.y = CITY.y - (y.round() as i32 - CITY.h / 2).clamp(0, CITY.h);
        a
    }
    // Returns true to close the plan. Nothing here changes the world or saves.
    pub(crate) fn handle(&mut self, action: Action, player: V) -> bool {
        use Action::*;
        let action = if let Click(x, y) = action {
            let hit = |r: Rect| r.overlaps(Rect::new(x, y, 1, 1));
            if hit(CITY) {
                let a = self.area(player);
                let tap = V(x as f32, y as f32);
                if let Some((i, _)) = ENTRANCES
                    .iter()
                    .enumerate()
                    .map(|(i, e)| (i, (project(e.outside, a) - tap).squared()))
                    .filter(|&(_, d)| d < 26. * 26.)
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                {
                    self.selected = i + 1;
                }
                return false;
            }
            if hit(QUIT) {
                return true;
            }
            if hit(PREV) {
                Previous
            } else if hit(NEXT) {
                Next
            } else if hit(ZOOM) {
                Confirm
            } else if hit(HOME) {
                Help
            } else {
                return false;
            }
        } else {
            action
        };
        let count = ENTRANCES.len() + 1;
        match action {
            Back | PauseKey | Select => return true,
            Next => self.selected = (self.selected + 1) % count,
            Previous => self.selected = (self.selected + count - 1) % count,
            Confirm | Space => self.zoom = !self.zoom,
            Help => self.selected = 0,
            _ => (),
        }
        false
    }
}
impl Menu<'_> {
    fn marker(&self, pos: V, r: i32, c: Color) {
        self.circle(pos, r + 2, MARK, 255);
        self.circle(pos, r, c, 255);
    }
    pub(super) fn mini(&self, player: V) {
        let s = self.screen;
        let r = mini_rect(player);
        let a = Rect::new(r.x + 3, r.y + 3, r.w - 6, r.h - 6);
        s.fill(r, [28, 58, 65, 255]);
        s.draw(&self.plan_art, Rect::new(0, 520, 110, 74), a);
        for e in ENTRANCES {
            if destination(e.room).is_some() {
                self.marker(project(e.outside, a), 2, QUEST)
            }
        }
        let pos = project(player, a);
        self.circle(pos, 6, [255; 3], 255);
        self.circle(pos, 4, ME, 255);
    }
    pub(super) fn plan(&self, d: &Activity, app: &App) {
        let p = &d.plan;
        let s = self.screen;
        let a = p.area(app.game.pos);
        s.fill(Rect::new(16, 84, 514, 349), [30, 60, 67, 255]);
        s.clip(Some(&CITY));
        s.draw(&self.plan_art, Rect::new(0, 0, 768, 520), a);
        for (i, e) in ENTRANCES.iter().enumerate() {
            let pos = project(e.outside, a);
            let quest = destination(e.room).is_some();
            if p.selected == i + 1 {
                self.circle(pos, 15, [255; 3], 255);
                self.circle(pos, 12, ME, 255);
            }
            self.marker(
                pos,
                if quest { 7 } else { 5 },
                if quest { QUEST } else { [255; 3] },
            );
        }
        let pos = project(app.game.pos, a);
        self.circle(pos, 9, [255; 3], 255);
        self.circle(pos, 7, ME, 255);
        self.circle(pos, 3, [255; 3], 255);
        s.clip(None);
        self.panel(CARD, Rect::new(545, 85, 234, 143));
        let (title, details) = if p.selected == 0 {
            ("Caramiel", "Ta position")
        } else {
            let z = ENTRANCES[p.selected - 1].room;
            (z.map().name, destination(z).unwrap_or("Visite libre"))
        };
        self.center(662, 114, NORMAL, INK, title);
        self.center(662, 151, SMALL, BLUE, details);
        self.marker(V(568., 195.), 6, QUEST);
        self.text(581, 195, SMALL, INK, "Atelier");
        self.marker(V(671., 195.), 6, ME);
        self.text(684, 195, SMALL, INK, "Toi");
        for (rect, label) in [
            (PREV, "← Lieu"),
            (NEXT, "Lieu →"),
            (
                ZOOM,
                if p.zoom {
                    "Vue générale"
                } else {
                    "Zoom  × 2"
                },
            ),
            (HOME, "Ma position"),
        ] {
            self.panel(if rect.y == ZOOM.y { PRIMARY } else { BUTTON }, rect);
            self.center(
                rect.x + rect.w / 2,
                rect.y + rect.h / 2,
                NORMAL,
                if rect.y == ZOOM.y { [255; 3] } else { INK },
                label,
            );
        }
        self.footer(
            "Touche un repère   ·   Flèches  Lieu     Entrée / A  Zoom     Échap / B  Retour",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_map_pins_select_and_zoom_to_the_real_doors() {
        let start = crate::world::START;
        let mut p = Plan::default();
        assert_eq!(ENTRANCES.len(), 18);
        assert_eq!(
            ENTRANCES
                .iter()
                .filter(|e| destination(e.room).is_some())
                .count(),
            5
        );
        for (i, e) in ENTRANCES.iter().enumerate() {
            let V(x, y) = project(e.outside, CITY);
            assert!(!p.handle(Action::Click(x.round() as i32, y.round() as i32), start));
            assert_eq!(p.selected, i + 1);
            p.handle(Action::Click(ZOOM.x + 1, ZOOM.y + 5), start);
            let area = p.area(start);
            assert_eq!(area.w, CITY.w * 2);
            let V(u, v) = project(e.outside, area);
            assert!(CITY.overlaps(Rect::new(u as i32, v as i32, 1, 1)));
            p.handle(Action::Confirm, start);
        }
        p.handle(Action::Next, start);
        assert_eq!(p.focus(start), start);
        p.handle(Action::Previous, start);
        assert_eq!(p.selected, ENTRANCES.len());
    }
}
