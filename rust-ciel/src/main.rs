#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
mod activities;
mod app;
mod bench;
mod cases;
mod controls;
mod editor;
mod journal;
mod menu;
mod pad;
mod platform;
mod rooms;
mod sound;
mod storage;
mod touch;
mod world;
use app::{App, Page, Panel};
use menu::Menu;
use platform::{Pixels, Rect, Screen, Texture};
use rooms::Zone;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use storage::Store;
use world::{Face, STEP, V};

struct Incoming {
    zone: Zone,
    decode: std::thread::JoinHandle<Result<Pixels, String>>,
}
struct Art {
    incoming: Option<Incoming>,
    ground: Texture,
    patch: Option<(Texture, Rect)>,
    room: Option<(Zone, Texture)>,
    walk: Texture,
    town: Texture,
    facade: Texture,
    ui: Texture,
    rect: HashMap<&'static str, Rect>,
}

// The courtyard is baked at one pixel per three world units. At zoom 0.68,
// 25 source pixels always project to 51 logical pixels. Snap the crop, not
// the camera, to that grid so filtering stays stable while the viewport moves.
fn courtyard_crop(source: Rect, x: i32, y: i32, view: Rect) -> (Rect, Rect) {
    let axis = |origin: i32, left: i32, width: i32, limit: i32| {
        // Keep a margin for bilinear filtering on both edges.
        let start = ((left - origin - 2).div_euclid(51) * 25).max(0);
        let end = (((left + width - origin + 2 + 50) / 51) * 25).min(limit);
        let offset = start / 25 * 51;
        (
            start,
            end - start,
            origin + offset,
            (end * 51 + 12) / 25 - offset,
        )
    };
    let (u, w, dx, dw) = axis(x, view.x, view.w, source.w);
    let (v, h, dy, dh) = axis(y, view.y, view.h, source.h);
    (Rect::new(u, v, w, h), Rect::new(dx, dy, dw, dh))
}

// Reuse the last small interior only while outside. Never keep two room
// textures or retain a large hall at the launcher.
fn keep_room(current: Zone, area: Rect, next: Zone, page: Page) -> bool {
    page != Page::Menu
        && (current == next || (next == Zone::Place && area.w * area.h <= 1400 * 920))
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
            incoming: None,
            patch: s
                .ground_target(1020, 510)
                .map(|t| (t, Rect::new(0, 0, 0, 0))),
            ground: s.texture(Zone::Place.map().art, true)?.opaque()?,
            facade: s.texture(include_bytes!("../assets/ateliers/facade.png"), true)?,
            walk: s.texture(include_bytes!("../assets/walk.png"), false)?,
            town: s.texture(include_bytes!("../assets/town.png"), false)?,
            ui: s.texture(include_bytes!("../assets/ui.png"), false)?,
            rect,
        })
    }

    fn preview(&self, s: &Screen) {
        s.draw(
            &self.walk,
            Rect::new(0, 0, 49, 49),
            Rect::new(527, 85, 147, 147),
        );
    }

    // Start near a small shop door. Replacing a retained room frees its
    // texture first. The worker never touches the renderer or the profile.
    fn approach(&mut self, s: &Screen, zone: Zone) {
        if self.room.as_ref().is_some_and(|(z, _)| *z == zone)
            || self
                .incoming
                .as_ref()
                .is_some_and(|pending| pending.zone == zone || !pending.decode.is_finished())
        {
            return;
        }
        self.incoming = None;
        if let Some((_, old)) = self.room.take() {
            s.release(old);
        }
        let bgra = s.bgra;
        if let Ok(decode) = std::thread::Builder::new()
            .name("ciel-png".into())
            .spawn(move || Pixels::decode(zone.map().art, bgra))
        {
            self.incoming = Some(Incoming { zone, decode });
        }
    }

    // With no queueing of textures, transfer a finished PNG in a spare
    // slice of the frame. Never wait here or touch SDL on the worker.
    fn stage_ready(&mut self, s: &Screen) -> Result<(), String> {
        if self.room.is_none()
            && self
                .incoming
                .as_ref()
                .is_some_and(|j| j.decode.is_finished())
        {
            let pending = self.incoming.take().unwrap();
            if let Ok(pixels) = pending.decode.join() {
                self.room = Some((pending.zone, Self::upload_room(s, pending.zone, pixels?)?));
            }
        }
        Ok(())
    }
    fn upload_room(s: &Screen, zone: Zone, pixels: Pixels) -> Result<Texture, String> {
        let texture = s.upload(pixels, true)?;
        match zone {
            // The studio is the only room with transparent pixels.
            Zone::Web => Ok(texture),
            _ => texture.opaque(),
        }
    }

    fn ground(&mut self, s: &Screen, view: Rect, x: i32, y: i32) -> Result<(), String> {
        let (src, dst) = courtyard_crop(self.ground.1, x, y, view);
        if src.w % 25 == 0 && src.h % 25 == 0 {
            if let Some((target, region)) = &mut self.patch {
                if src.x < region.x
                    || src.y < region.y
                    || src.x + src.w > region.x + region.w
                    || src.y + src.h > region.y + region.h
                {
                    let left = (src.x - 50).clamp(0, (self.ground.1.w - 500) / 25 * 25);
                    let top = (src.y - 25).clamp(0, (self.ground.1.h - 250) / 25 * 25);
                    *region = Rect::new(left, top, 500, 250);
                    if !s.resample(&self.ground, *region, target)? {
                        s.release(self.patch.take().unwrap().0);
                    }
                }
            }
            if let Some((target, region)) = &self.patch {
                let cropped = dst.moved((src.x - region.x) / 25 * 51, (src.y - region.y) / 25 * 51);
                s.draw(target, cropped, dst);
                return Ok(());
            }
        }
        s.draw(&self.ground, src, dst);
        Ok(())
    }

    fn render(&mut self, s: &Screen, app: &App, menu: &Menu) -> Result<bool, String> {
        s.clear();
        let zone = app.game.stay.zone;
        if self
            .room
            .as_ref()
            .is_some_and(|(z, t)| !keep_room(*z, t.1, zone, app.page))
        {
            s.release(self.room.take().unwrap().1);
        }
        if app.page == Page::Menu {
            self.incoming = None;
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
        if zone == Zone::Place && app.page == Page::Play {
            // Leave about 0.37 s at sprint speed before the 110-unit door.
            // Two adjacent shops are 460 units apart, so the ranges stay separate.
            if let Some(door) = rooms::ENTRANCES.iter().find(|e| {
                (g.pos - e.outside).squared() <= 215. * 215. && e.room.map().size == V(1400., 920.)
            }) {
                self.approach(s, door.room);
            }
        }
        if self.room.is_none() && zone != Zone::Place {
            let ready = self
                .incoming
                .take()
                .filter(|pending| pending.zone == zone)
                .and_then(|pending| pending.decode.join().ok());
            let pixels = ready.unwrap_or_else(|| Pixels::decode(zone.map().art, s.bgra))?;
            let texture = Self::upload_room(s, zone, pixels)?;
            self.room = Some((zone, texture));
        }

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
        let dest = Rect::new(
            x,
            y,
            (extent.0 * zoom).round() as i32,
            (extent.1 * zoom).round() as i32,
        );
        if zone == Zone::Place {
            self.ground(s, view, x, y)?;
            menu.shops(&screen_pos);
        } else if let Some((_, room)) = &self.room {
            s.draw(room, room.1, dest);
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
        for obj in g.bodies {
            if obj.image == "-" {
                continue;
            }
            if !player_drawn && g.pos.1 < obj.sort_y() {
                draw_player();
                player_drawn = true;
            }
            if obj.image == "studio" {
                let (x, y) = screen_pos(V(obj.center.0, obj.depth));
                let r = Rect::new(x + obj.offset.0, y + obj.offset.1, 272, 212);
                if r.overlaps(view) {
                    s.draw(&self.facade, self.facade.1, r);
                }
                continue;
            }
            let (x, y) = screen_pos(V(obj.center.0, obj.depth));
            if x + obj.offset.0 >= view.x + view.w || y + obj.offset.1 >= view.y + view.h {
                continue;
            }
            let mut src = self.rect[obj.image];
            if obj.image == "water" {
                let frame = app.water_frame();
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
        } else if playing {
            // The centre is transparent. The live HUD replaces the baked footer.
            src.h = 122;
        }
        s.draw(&self.ui, src, src.moved(0, 0));
        Ok(visible)
    }
}

// Compare just the visible, animated layers. Advancing a timer alone does
// not change a pixel. Inputs and OS requests are handled separately.
fn layers(app: &App) -> impl PartialEq + std::fmt::Debug {
    let g = &app.game;
    (
        g.pos,
        g.face,
        g.frame(),
        app.water_frame(),
        app.escort,
        app.lift,
        app.touch.direction(),
        app.touch.keys,
        (app.touch.carrying(), app.touch.carried()),
        app.input.len(),
        app.activity
            .as_ref()
            .and_then(|a| a.editor.as_ref())
            .map(|e| e.code.len()),
    )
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
    let mut sound = sound::Sound::default();
    let mut enabled = false;
    let mut first = true;
    let mut last = Instant::now();
    let mut debt = 0.;
    let mut water_visible = true;
    let budget = Duration::from_secs_f64(1. / 30.);
    let mut deadline = last;
    loop {
        let start = Instant::now();
        let before = layers(&app);
        s.pad.borrow_mut().testing = app.panel == Panel::Test;
        let (dir, fast, changed) = s.input(|event| app.action(event));
        if app.audio != enabled {
            if sound.set(app.audio) {
                enabled = app.audio
            } else {
                app.audio = false;
                app.message = Some("Sortie audio indisponible sur cet appareil.");
            }
        }
        if std::mem::take(&mut app.chime) {
            sound.confirm();
        }
        app.apply_display(|yes| s.fullscreen(yes));
        if app.page == Page::Quit {
            break;
        }
        debt += (start - last).as_secs_f32().min(0.1);
        last = start;
        while debt >= STEP {
            app.tick(dir, fast, water_visible);
            debt -= STEP;
        }
        if first || changed || before != layers(&app) {
            water_visible = art.render(&s, &app, &menu)?;
            menu.draw(&app);
            if app.page == Page::Menu && app.panel == Panel::None && !app.save_failed {
                art.preview(&s);
            }
            s.draw_pointer();
            s.present();
            first = false;
        }
        if art.incoming.is_some() && start.elapsed() < budget / 2 {
            art.stage_ready(&s)?;
        }
        // Avoid accumulating sleep jitter. After a slow frame, resume from
        // now instead of drawing a burst of catch-up frames.
        let now = Instant::now();
        deadline = (deadline + budget).max(now);
        std::thread::sleep(deadline - now);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
