//! Coordinates are the original Godot world units, with the origin at the player's feet.
use crate::rooms::{Stay, Zone};
use std::ops::{Add, Mul, Sub};

pub const ZOOM: f32 = 0.68;
pub const STEP: f32 = 1. / 60.;
const RADIUS: f32 = 10.;
const SPEED: f32 = 260.;
pub const START: V = V(2610., 1780.);

#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct V(pub f32, pub f32);
impl Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        V(self.0 + b.0, self.1 + b.1)
    }
}
impl Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        V(self.0 - b.0, self.1 - b.1)
    }
}
impl Mul<f32> for V {
    type Output = Self;
    fn mul(self, b: f32) -> Self {
        V(self.0 * b, self.1 * b)
    }
}
impl V {
    pub fn squared(self) -> f32 {
        self.0 * self.0 + self.1 * self.1
    }
    pub fn length(self) -> f32 {
        self.0.hypot(self.1)
    }
    fn capped(self, max: f32) -> Self {
        let n = self.length();
        if n > max {
            self * (max / n)
        } else {
            self
        }
    }
}

// One row per StaticBody2D. A zero half-height denotes a circle.
pub struct Body {
    pub center: V,
    half: V,
    pub depth: f32,
    pub image: &'static str,
    pub offset: (i32, i32),
}
impl Body {
    fn parse(line: &'static str) -> Self {
        let mut fields = line.split_whitespace();
        let mut number = || fields.next().unwrap().parse::<f32>().unwrap();
        Self {
            center: V(number(), number()),
            half: V(number(), number()),
            depth: number(),
            image: fields.next().unwrap(),
            offset: (
                fields.next().unwrap().parse().unwrap(),
                fields.next().unwrap().parse().unwrap(),
            ),
        }
    }

    // The fountain sprite extends far below the centre of its footprint.
    // Keep the original blit anchor but sort by the waterline, not the shadow.
    pub fn sort_y(&self) -> f32 {
        if self.image == "water" {
            self.center.1 - 40.
        } else {
            self.depth
        }
    }

    fn contact(&self, d: V) -> (V, f32) {
        let V(x, y) = self.half;
        if y == 0. {
            (d, x + RADIUS)
        } else {
            (d - V(d.0.clamp(-x, x), d.1.clamp(-y, y)), RADIUS)
        }
    }

    // Project the feet out along the contact normal, retaining tangential motion.
    // The maximum step (286/60) is smaller than the radius, even at full sprint.
    fn outside(&self, d: V) -> bool {
        let V(x, y) = self.half;
        d.0.abs() >= x + RADIUS || d.1.abs() >= (if y == 0. { x } else { y }) + RADIUS
    }
    fn resolve(&self, point: &mut V) {
        let d = *point - self.center;
        if self.outside(d) {
            return;
        }
        let (normal, reach) = self.contact(d);
        let distance = normal.length();
        if distance < reach && distance > 0. {
            *point = *point + normal * ((reach - distance) / distance)
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Face {
    Down,
    Up,
    Left,
    Right,
}

pub struct Game {
    pub stay: Stay,
    pub pos: V,
    pub bodies: &'static [Body],
    pub face: Face,
    pub water: f32,
    pub reduce_motion: bool,
    velocity: V,
    phase: f32,
    walking: bool,
}

impl Game {
    pub fn new() -> Self {
        Self::in_zone(Zone::Place)
    }
    pub fn in_zone(zone: Zone) -> Self {
        let bodies = zone.map().obstacles.get_or_init(|| {
            let map = zone.map().walls;
            let mut bodies: Vec<_> = map.lines().map(Body::parse).collect();
            // The local is a separate map. Close the gap at its interactive threshold.
            if zone == Zone::Hall {
                bodies.push(Body::parse("2238 3500 12 126 3500 - 0 0"));
            }
            if zone == Zone::Place {
                bodies.push(Body::parse("3690 875 170 72 947 studio -136 -208"));
            }
            bodies.sort_by(|a, b| a.sort_y().total_cmp(&b.sort_y()));
            bodies
        });
        Self {
            stay: Stay {
                zone,
                ..Stay::default()
            },
            pos: START,
            bodies,
            face: Face::Down,
            phase: 0.,
            velocity: V::default(),
            walking: false,
            water: 0.,
            reduce_motion: false,
        }
    }
    pub fn resume(&mut self, stay: Stay, pos: V, face: Face) {
        if self.stay.zone != stay.zone {
            self.bodies = Self::in_zone(stay.zone).bodies;
        }
        self.stay = stay;
        // A Ville save may be under the new house.
        let moved = stay.zone == Zone::Place
            && !self.can_stand(pos)
            && self.valid_saved_position(pos, true);
        self.restore(if moved { V(3690., 1053.) } else { pos }, face);
    }
    pub fn view(&self) -> (V, f32) {
        let m = self.stay.zone.map();
        (m.size, m.zoom)
    }
    pub fn restore(&mut self, pos: V, face: Face) {
        self.pos = pos;
        self.face = face;
        self.water = 0.;
        self.stop();
    }

    pub fn stop(&mut self) {
        self.velocity = V::default();
        self.walking = false;
        self.phase = 0.;
    }

    pub fn can_stand(&self, pos: V) -> bool {
        self.valid_saved_position(pos, false)
    }
    pub fn valid_saved_position(&self, pos: V, before_studio: bool) -> bool {
        // Inner edge of the four perimeter walls, plus the feet. Allow for f32
        // rounding at a tangent when reloading a position against an obstacle.
        let (V(w, h), _) = self.view();
        let (x, y) = if self.stay.zone == Zone::A {
            (54., 60.)
        } else {
            (74., 74.)
        };
        (x..=w - x).contains(&pos.0)
            && (y..=h - y + if self.stay.zone == Zone::A { 6. } else { 0. }).contains(&pos.1)
            && self
                .bodies
                .iter()
                .filter(|b| !before_studio || b.image != "studio")
                .all(|b| {
                    let delta = pos - b.center;
                    if b.outside(delta) {
                        return true;
                    }
                    let (normal, reach) = b.contact(delta);
                    normal.length() + 0.001 >= reach
                })
    }

    pub fn camera(&self, width: i32, height: i32) -> V {
        let (V(map_w, map_h), zoom) = self.view();
        let offset = if self.stay.zone == Zone::Place {
            100.
        } else {
            0.
        };
        let w = width as f32 / (2. * zoom);
        let h = height as f32 / (2. * zoom);
        V(
            self.pos.0.clamp(w, map_w - w),
            (self.pos.1 - offset).clamp(h, map_h - h),
        )
    }
    pub fn frame(&self) -> i32 {
        if self.walking {
            return (self.phase * 10.) as i32 % 4;
        }
        // Same weighted rest, breath and blink as idle_* in walk.tres.
        match (self.phase * 10.) as u32 % 41 {
            14..=19 | 35..=40 => 4,
            29 => 5,
            _ => 0,
        }
    }
    pub fn tick(&mut self, input: V, sprint: bool, water_visible: bool) {
        if self.stay.zone == Zone::Place && water_visible && !self.reduce_motion {
            self.water = (self.water + STEP) % 2.;
        }
        let before = self.pos;
        let dir = input.capped(1.);
        if dir != V::default() {
            self.face = if dir.0.abs() > dir.1.abs()
                || (dir.0.abs() == dir.1.abs() && matches!(self.face, Face::Left | Face::Right))
            {
                if dir.0 > 0. {
                    Face::Right
                } else {
                    Face::Left
                }
            } else if dir.1 > 0. {
                Face::Down
            } else {
                Face::Up
            };
            let goal = dir * (SPEED * if sprint { 1.1 } else { 1. });
            self.velocity = self.velocity + (goal - self.velocity).capped(2400. * STEP);
            self.pos = self.pos + self.velocity * STEP;
            // Slide along the normal rather than rejecting a diagonal step.
            // At a junction, a second surface may push back through the first.
            // Keep the legal tangent component instead of freezing both axes.
            let desired = self.pos;
            for _ in 0..4 {
                let prior = self.pos;
                for b in self.bodies {
                    b.resolve(&mut self.pos);
                }
                if prior == self.pos {
                    break;
                }
            }
            if self.pos != desired && !self.can_stand(self.pos) {
                self.pos = [V(desired.0, before.1), V(before.0, desired.1)]
                    .into_iter()
                    .find(|p| self.can_stand(*p))
                    .unwrap_or(before);
            }
            self.velocity = (self.pos - before) * (1. / STEP);
        } else {
            self.velocity = V::default()
        }
        let walking = (self.pos - before).length() > 0.01;
        if self.walking != walking {
            self.phase = 0.;
            self.walking = walking
        }
        if self.reduce_motion && !walking {
            self.phase = 0.;
            return;
        }
        let rate = if walking {
            (self.velocity.length() / SPEED).clamp(0.35, 1.1)
        } else {
            1.
        };
        self.phase = (self.phase + STEP * rate) % if walking { 0.4 } else { 4.1 };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn walk(g: &mut Game, v: V, n: usize) {
        for _ in 0..n {
            g.tick(v, true, true)
        }
    }
    #[test]
    fn rejects_invalid_spawns_but_accepts_contact() {
        let g = Game::new();
        assert!(g.can_stand(START));
        assert!(g.can_stand(V(2610., 1705.)));
        for p in [
            V(2610., 1600.),
            V(2820., 1849.),
            V(0., 0.),
            V(f32::NAN, 100.),
            V(100., f32::INFINITY),
        ] {
            assert!(!g.can_stand(p), "{p:?}");
        }
    }

    #[test]
    fn contact_between_facade_and_post_is_saveable_and_can_be_left() {
        let mut g = Game::new();
        g.pos = V(925., 2770.);
        for _ in 0..90 {
            g.tick(V(-1., -1.), true, false);
            assert!(g.can_stand(g.pos), "{:?}", g.pos);
        }
        walk(&mut g, V(1., 0.), 12);
        assert!(g.pos.0 > 925.);
    }

    #[test]
    fn pause_keeps_saved_character_on_screen_at_the_map_edges() {
        let mut g = Game::new();
        for y in [74., 2986.] {
            g.pos = V(2200., y);
            let cam = g.camera(772, 308);
            let feet = 154. + (y - cam.1) * ZOOM;
            assert!((42.0..306.0).contains(&feet));
        }
    }

    #[test]
    fn sprint_increases_speed_and_stop_resets_momentum() {
        let mut walk = Game::new();
        let mut run = Game::new();
        for _ in 0..60 {
            walk.tick(V(1., 0.), false, true);
            run.tick(V(1., 0.), true, true);
        }
        assert!((run.pos.0 - walk.pos.0) > 20.);
        run.stop();
        assert_eq!(run.velocity, V::default());
        assert_eq!(run.frame(), 0);
    }

    #[test]
    fn fountain_from_all_sides() {
        let mut g = Game::new();
        assert_eq!(g.bodies.len(), 94);
        for d in [V(1., 0.), V(-1., 0.), V(0., 1.), V(0., -1.)] {
            let center = V(2610., 1600.);
            g.pos = center - d * 165.;
            walk(&mut g, d, 120);
            assert!(((g.pos - center).length() - 105.).abs() < 0.01);
            assert!(!g.walking);
        }
    }
    #[test]
    fn slide_around_basin_and_hit_bench() {
        let mut g = Game::new();
        walk(&mut g, V(0., -1.), 50);
        walk(&mut g, V(1., -1.), 48);
        assert!(g.pos.0 > 2715. && g.pos.1 < 1600.);
        g.pos = V(2820., 1760.);
        walk(&mut g, V(0., 1.), 60);
        assert_eq!(g.pos.1, 1820.);
        walk(&mut g, V(1., 1.), 12);
        assert!(g.pos.0 > 2820.);
        assert_eq!(g.pos.1, 1820.);
    }
    #[test]
    fn panel_and_perimeter() {
        let mut g = Game::new();
        g.pos = V(2820., 1610.);
        walk(&mut g, V(0., -1.), 60);
        assert_eq!(g.pos.1, 1552.);
        g.pos = V(2160., 2920.);
        walk(&mut g, V(0., 1.), 120);
        assert_eq!(g.pos.1, 2986.);
    }
    #[test]
    fn speed_stop_blink_and_water() {
        let mut g = Game::new();
        for _ in 0..60 {
            g.tick(V(1., 1.), false, false)
        }
        let distance = (g.pos - START).length();
        assert!(distance > 247. && distance < 260.);
        assert_eq!(g.water, 0.);
        let at = g.pos;
        for _ in 0..176 {
            g.tick(V::default(), false, true)
        }
        assert_eq!(at, g.pos);
        assert_eq!(g.frame(), 5);
        assert!(g.water > 0.);
    }
}
