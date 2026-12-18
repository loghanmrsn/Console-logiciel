mod app;
mod menu;
mod platform;
mod storage;
mod world;
use app::{App, Page, Panel};
use menu::Menu;
use platform::{Rect, Screen, Texture};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use storage::Store;
use world::{STEP, V, ZOOM};

struct Art {
    ground: Texture,
    walk: Texture,
    town: Texture,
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
            ground: s.texture(include_bytes!("../assets/courtyard.png"), true)?,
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

    fn render(&self, s: &Screen, app: &App) -> bool {
        s.clear();
        // The launcher needs only a static crop of the existing atlas.
        if app.page == Page::Menu || app.panel != Panel::None || app.save_failed {
            return false;
        }
        let g = &app.game;
        let playing = app.page == Page::Play;
        let view = Rect::new(14, 54, 772, if playing { 390 } else { 308 });
        let camera = g.camera(view.w, view.h);
        let screen_pos = |v: V| {
            let V(x, y) = (v - camera) * ZOOM;
            (
                view.x + view.w / 2 + x.round() as i32,
                view.y + view.h / 2 + y.round() as i32,
            )
        };
        s.clip(Some(&view));
        let (x, y) = screen_pos(V(0., 0.));
        s.draw(
            &self.ground,
            Rect::new(0, 0, 1507, 1020),
            Rect::new(x, y, 3074, 2081),
        );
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
        let src = self.rect[if playing { "game" } else { "menu" }];
        s.draw(&self.ui, src, src.moved(0, 0));
        visible
    }
}

fn main() -> Result<(), String> {
    let s = Screen::open()?;
    let art = Art::load(&s)?;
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
        while debt >= STEP {
            app.tick(dir, fast, water_visible);
            debt -= STEP;
        }
        // An idle scene in reduced-motion mode has no animated layers.
        // Key releases and window exposure still force a redraw.
        let animate = app.page == Page::Play && (!app.game.reduce_motion || dir != V::default());
        if first || changed || animate || app.game.frame() != last_frame {
            water_visible = art.render(&s, &app);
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
