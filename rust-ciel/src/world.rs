//! Coordinates are the original Godot world units, with the origin at the player's feet.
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
    fn length(self) -> f32 {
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

    // Project the feet out along the contact normal, retaining tangential motion.
    // The maximum step (286/60) is smaller than the radius, even at full sprint.
    fn resolve(&self, point: &mut V) {
        let d = *point - self.center;
        let V(x, y) = self.half;
        if d.0.abs() >= x + RADIUS || d.1.abs() >= (if y == 0. { x } else { y }) + RADIUS {
            return;
        }
        let (normal, reach) = if y == 0. {
            (d, x + RADIUS)
        } else {
            (d - V(d.0.clamp(-x, x), d.1.clamp(-y, y)), RADIUS)
        };
        let distance = normal.length();
        if distance < reach && distance > 0. {
            *point = *point + normal * ((reach - distance) / distance)
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Page {
    Menu,
    Play,
    Pause,
    Quit,
}
#[derive(Copy, Clone)]
pub enum Action {
    Select,
    Confirm,
    Back,
    PauseKey,
    Close,
}
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Face {
    Down,
    Up,
    Left,
    Right,
}

pub struct Game {
    pub page: Page,
    pub quit_selected: bool,
    pub pos: V,
    pub bodies: Vec<Body>,
    pub face: Face,
    pub water: f32,
    velocity: V,
    phase: f32,
    walking: bool,
}

impl Game {
    pub fn new() -> Self {
        let mut bodies: Vec<_> = include_str!("../assets/courtyard.txt")
            .lines()
            .map(Body::parse)
            .collect();
        bodies.sort_by(|a, b| a.depth.total_cmp(&b.depth));
        Self {
            page: Page::Menu,
            quit_selected: false,
            pos: START,
            bodies,
            face: Face::Down,
            phase: 0.,
            velocity: V::default(),
            walking: false,
            water: 0.,
        }
    }
    pub fn action(&mut self, action: Action) {
        use Action::*;
        use Page::*;
        self.page = match (self.page, action) {
            (_, Close) | (Menu, Back) => Quit,
            (Play, Back | PauseKey) => Pause,
            (Pause, Back | PauseKey) => Play,
            (Menu | Pause, Confirm) => {
                if self.quit_selected {
                    Quit
                } else {
                    Play
                }
            }
            (Menu | Pause, Select) => {
                self.quit_selected = !self.quit_selected;
                return;
            }
            _ => return,
        };
        self.quit_selected = false;
        self.velocity = V::default();
    }
    pub fn camera(&self, width: i32, height: i32) -> V {
        let w = width as f32 / (2. * ZOOM);
        let h = height as f32 / (2. * ZOOM);
        V(
            self.pos.0.clamp(w, 4520. - w),
            (self.pos.1 - 100.).clamp(h, 3060. - h),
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
        if self.page != Page::Play {
            return;
        }
        if water_visible {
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
            for _ in 0..2 {
                for b in &self.bodies {
                    b.resolve(&mut self.pos);
                }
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
    fn playing() -> Game {
        let mut g = Game::new();
        g.action(Action::Confirm);
        g
    }
    fn walk(g: &mut Game, v: V, n: usize) {
        for _ in 0..n {
            g.tick(v, true, true)
        }
    }
    #[test]
    fn cold_start_pause_resume_exit() {
        let mut g = Game::new();
        g.action(Action::PauseKey);
        assert_eq!(g.page, Page::Menu);
        walk(&mut g, V(1., 0.), 30);
        assert_eq!(g.pos, START);
        g.action(Action::Confirm);
        walk(&mut g, V(0., -1.), 30);
        g.action(Action::Back);
        let at = g.pos;
        walk(&mut g, V(1., 0.), 30);
        assert_eq!(at, g.pos);
        g.action(Action::Back);
        assert_eq!(g.page, Page::Play);
        g.action(Action::Back);
        g.action(Action::Select);
        g.action(Action::Confirm);
        assert_eq!(g.page, Page::Quit);
    }
    #[test]
    fn fountain_from_all_sides() {
        let mut g = playing();
        assert_eq!(g.bodies.len(), 93);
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
        let mut g = playing();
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
        let mut g = playing();
        g.pos = V(2820., 1610.);
        walk(&mut g, V(0., -1.), 60);
        assert_eq!(g.pos.1, 1552.);
        g.pos = V(2160., 2920.);
        walk(&mut g, V(0., 1.), 120);
        assert_eq!(g.pos.1, 2986.);
    }
    #[test]
    fn speed_stop_blink_and_water() {
        let mut g = playing();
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
