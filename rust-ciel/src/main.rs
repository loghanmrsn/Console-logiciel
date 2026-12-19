mod activities;
mod app;
mod bench;
mod editor;
mod menu;
mod platform;
mod rooms;
mod storage;
mod world;
use app::{App, Page, Panel};
use menu::Menu;
use platform::{Rect, Screen, Texture};
use rooms::Zone;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use storage::Store;
use world::{Face, STEP, V};

struct Art {
    ground: Texture,
    room: Option<(Zone, Texture)>,
    walk: Texture,
    town: Texture,
    facade: Texture,
    ui: Texture,
    rect: HashMap<&'static str, Rect>,
}

impl Art {
    fn load(s: &Screen) -> Result<Self, String> {
        let rect = include_str!("../assets/atlas.txt")
            .lines()
            .map(|line| {
                let mut fields = line.split_whitespace();
                let id = fields.next().unwrap();
                let mut n = || fields.next().unwrap().parse().unwrap();
                (id, Rect::new(n(), n(), n(), n()))
            })
            .collect();
        Ok(Self {
            room: None,
            ground: s.texture(Zone::Place.map().art, true)?,
            facade: s.texture(include_bytes!("../assets/ateliers/facade.png"), true)?,
            walk: s.texture(include_bytes!("../assets/walk.png"), false)?,
            town: s.texture(include_bytes!("../assets/town.png"), false)?,
            ui: s.texture(include_bytes!("../assets/ui.png"), false)?,
            rect,
        })
    }

    fn preview(&self, s: &Screen) {
        s.draw(
            &self.ground,
            Rect::new(704, 438, 332, 184),
            Rect::new(420, 109, 332, 184),
        );
        let mut water = self.rect["water"];
        water.w /= 6;
        water.h /= 4;
        s.draw(&self.town, water, Rect::new(548, 160, 79, 84));
        s.draw(
            &self.walk,
            Rect::new(0, 0, 49, 49),
            Rect::new(565, 235, 49, 49),
        );
    }

    fn render(&mut self, s: &Screen, app: &App, menu: &Menu) -> Result<bool, String> {
        s.clear();
        let zone = app.game.stay.zone;
        if self
            .room
            .as_ref()
            .is_some_and(|(z, _)| *z != zone || app.page == Page::Menu)
        {
            s.release(self.room.take().unwrap().1);
        }
        if app.page == Page::Menu
            || app.panel != Panel::None
            || app.save_failed
            || app.activity.is_some()
        {
            return Ok(false);
        }
        let g = &app.game;
        let (extent, zoom) = g.view();
        if self.room.is_none() && zone != Zone::Place {
            self.room = Some((zone, s.texture(zone.map().art, true)?));
        }
        let ground = self.room.as_ref().map_or(&self.ground, |(_, t)| t);
        let playing = app.page == Page::Play;
        let view = Rect::new(14, 54, 772, if playing { 390 } else { 308 });
        let camera = g.camera(view.w, view.h);
        let screen_pos = |v: V| {
            let V(x, y) = (v - camera) * zoom;
            (
                view.x + view.w / 2 + x.round() as i32,
                view.y + view.h / 2 + y.round() as i32,
            )
        };
        s.clip(Some(&view));
        let (x, y) = screen_pos(V(0., 0.));
        s.draw(
            ground,
            ground.1,
            Rect::new(
                x,
                y,
                (extent.0 * zoom).round() as i32,
                (extent.1 * zoom).round() as i32,
            ),
        );
        if zone == Zone::Place {
            menu.shops(&screen_pos);
        }
        if app.escort > 0 {
            let frame = 156 - app.escort as i32;
            if frame < 78 {
                s.fill(view, [210, 217, 218, 255]);
                for i in 0..10 {
                    s.fill(Rect::new(222, 94 + i * 32, 356, 29), [181, 192, 194, 255]);
                    s.fill(Rect::new(222, 94 + i * 32, 356, 5), [244, 247, 247, 255]);
                }
            }
            for i in 0..2 {
                let (x, y, face) = if frame < 78 {
                    (356 + i * 76, 330 - frame * 5 / 2 + i * 37, Face::Up)
                } else {
                    (235 + (frame - 78) * 4 - i * 75, 236 + i * 30, Face::Right)
                };
                s.draw(
                    &self.walk,
                    Rect::new(frame / 6 % 4 * 49, face as i32 * 49, 49, 49),
                    Rect::new(x, y, 52, 52),
                );
            }
            s.clip(None);
            return Ok(false);
        }
        // The vendor stands at the shop counter. The desk already blocks movement.
        if zone == Zone::Hardware {
            let (x, y) = screen_pos(V(214., 447.));
            s.draw(
                &self.walk,
                Rect::new(0, 0, 49, 49),
                Rect::new(x - 24, y - 47, 49, 49),
            );
        }
        if zone == Zone::Web {
            let (x, y) = screen_pos(V(400., 472.));
            s.draw(
                &self.walk,
                Rect::new(0, 0, 49, 49),
                Rect::new(x - 24, y - 47, 49, 49),
            );
        }
        let draw_player = || {
            let (x, y) = screen_pos(g.pos);
            let src = Rect::new(g.frame() * 49, g.face as i32 * 49, 49, 49);
            s.draw(&self.walk, src, Rect::new(x - 22, y - 42, 44, 44));
        };
        let mut player_drawn = false;
        let mut visible = false;
        for obj in &g.bodies {
            if obj.image == "-" {
                continue;
            }
            if !player_drawn && g.pos.1 < obj.sort_y() {
                draw_player();
                player_drawn = true;
            }
            if obj.image == "studio" {
                let (x, y) = screen_pos(V(obj.center.0, obj.depth));
                s.draw(
                    &self.facade,
                    self.facade.1,
                    Rect::new(x + obj.offset.0, y + obj.offset.1, 272, 212),
                );
                continue;
            }
            let mut src = self.rect[obj.image];
            let (x, y) = screen_pos(V(obj.center.0, obj.depth));
            if obj.image == "water" {
                let frame = (g.water * 12.) as i32;
                src.w /= 6;
                src.h /= 4;
                src.x += frame % 6 * src.w;
                src.y += frame / 6 * src.h;
            }
            let dst = src.moved(x + obj.offset.0, y + obj.offset.1);
            if !view.overlaps(dst) {
                continue;
            }
            if obj.image == "water" {
                // Godot town_visual.gd animates only the spray, not the shadow.
                visible = view.overlaps(Rect::new(x - 46, y - 141, 92, 108));
            }
            s.draw(&self.town, src, dst)
        }
        if !player_drawn {
            draw_player()
        }
        s.clip(None);
        let mut src = self.rect[if playing { "game" } else { "menu" }];
        if zone != Zone::Place {
            src.h = 54;
        }
        s.draw(&self.ui, src, src.moved(0, 0));
        Ok(visible)
    }
}

fn main() -> Result<(), String> {
    let s = Screen::open()?;
    let mut art = Art::load(&s)?;
    let menu = Menu::load(&s)?;
    let mut app = App::new(
        Store::local().map_err(|e| e.to_string())?,
        s.compact_screen(),
    );
    if app.fullscreen && s.fullscreen(true).is_err() {
        app.fullscreen = false;
        app.message = Some("Plein écran indisponible. Mode fenêtré actif.");
    }
    let mut first = true;
    let mut last = Instant::now();
    let mut debt = 0.;
    let mut water_visible = true;
    let budget = Duration::from_secs_f64(1. / 30.);
    loop {
        let start = Instant::now();
        let (dir, fast, changed) = s.input(|event| app.action(event));
        app.apply_display(|yes| s.fullscreen(yes));
        if app.page == Page::Quit {
            break;
        }
        debt += (start - last).as_secs_f32().min(0.1);
        last = start;
        let last_frame = app.game.frame();
        let escort = app.escort;
        while debt >= STEP {
            app.tick(dir, fast, water_visible);
            debt -= STEP;
        }
        // An idle scene in reduced-motion mode has no animated layers.
        // Key releases and window exposure still force a redraw.
        let animate = app.page == Page::Play
            && app.activity.is_none()
            && (!app.game.reduce_motion || dir != V::default());
        if first || changed || animate || escort != app.escort || app.game.frame() != last_frame {
            water_visible = art.render(&s, &app, &menu)?;
            menu.draw(&app);
            if app.page == Page::Menu && app.panel == Panel::None && !app.save_failed {
                art.preview(&s);
            }
            s.present();
            first = false;
        }
        std::thread::sleep(budget.saturating_sub(start.elapsed()));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
