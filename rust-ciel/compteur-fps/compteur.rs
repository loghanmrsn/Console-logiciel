//! Meter for a disposable instrumented build. No logging or profile writes.
use super::{Action, App, Menu, Page, Panel, Rect, NORMAL, SMALL};
use std::time::{Duration, Instant};

const SECOND: Duration = Duration::from_secs(1);
const WIDTH: i32 = 425;
const LABELS: [&str; 5] = ["FPS", "Moy. ms", "P95 ms", "Coût ms", "RAM Mio"];

#[derive(Default)]
struct Window {
    frames: u32,
    intervals: Vec<f64>,
    peak: Duration,
}

impl Window {
    fn finish(&mut self, elapsed: Duration, rss: Option<u64>) -> [String; 5] {
        let n = self.intervals.len();
        let mut out = ["Repos", "-", "-", "-", "-"].map(String::from);
        if self.frames > 0 {
            out[0] = format!("{:.1}", self.frames as f64 / elapsed.as_secs_f64());
            out[3] = format!("{:.1}", self.peak.as_secs_f64() * 1000.);
        }
        if n != 0 {
            self.intervals.sort_unstable_by(f64::total_cmp);
            out[1] = format!("{:.1}", self.intervals.iter().sum::<f64>() / n as f64);
            out[2] = format!("{:.1}", self.intervals[(95 * n).div_ceil(100) - 1]);
        }
        if let Some(kib) = rss {
            out[4] = format!("{:.1}", kib as f64 / 1024.);
        }
        self.intervals.clear();
        self.peak = Duration::ZERO;
        self.frames = 0;
        out
    }
}

#[cfg(any(unix, test))]
fn parse_rss(status: &str) -> Option<u64> {
    let line = status
        .lines()
        .find_map(|line| line.strip_prefix("VmRSS:"))?;
    let mut parts = line.split_whitespace();
    let value = parts.next()?.parse().ok()?;
    (parts.next()? == "kB").then_some(value)
}

#[cfg(windows)]
fn memory() -> Option<u64> {
    // PROCESS_MEMORY_COUNTERS (psapi.h), sizes in bytes.
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        size: u32,
        faults: u32,
        peak: usize,
        working_set: usize,
        quota_and_pagefile: [usize; 6],
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
        fn K32GetProcessMemoryInfo(
            process: *mut std::ffi::c_void,
            out: *mut Counters,
            size: u32,
        ) -> i32;
    }
    let size = std::mem::size_of::<Counters>() as u32;
    let mut c = Counters {
        size,
        ..Default::default()
    };
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, size) };
    (ok != 0).then_some((c.working_set / 1024) as u64)
}

#[cfg(unix)]
fn memory() -> Option<u64> {
    parse_rss(&std::fs::read_to_string("/proc/self/status").ok()?)
}

pub(crate) struct Meter {
    visible: bool,
    since: Instant,
    last: Option<Instant>,
    sample: Window,
    values: [String; 5],
}

impl Meter {
    pub fn new(now: Instant) -> Self {
        let mut sample = Window::default();
        sample.intervals.reserve(36);
        let values = sample.finish(SECOND, memory());
        Self {
            visible: true,
            since: now,
            last: None,
            sample,
            values,
        }
    }

    pub fn record(&mut self, start: Instant, presented: Instant, game_frame: bool) {
        if !self.visible || !game_frame {
            // A skipped frame is intentional. Never turn a menu wait into a stall.
            self.last = None;
            return;
        }
        if let Some(prev) = self.last {
            self.sample
                .intervals
                .push((presented - prev).as_secs_f64() * 1000.);
        }
        self.last = Some(presented);
        self.sample.frames += 1;
        self.sample.peak = self.sample.peak.max(presented - start);
    }

    pub fn refresh(&mut self, now: Instant) -> bool {
        let elapsed = now.saturating_duration_since(self.since);
        if !self.visible || elapsed < SECOND {
            return false;
        }
        self.since = now;
        let next = self.sample.finish(elapsed, memory());
        let dirty = self.values != next;
        self.values = next;
        dirty
    }

    fn area(app: &App) -> Rect {
        if app.activity.is_some() {
            Rect::new(0, 0, 640, 31)
        } else if app.page == Page::Menu && app.panel == Panel::None {
            Rect::new(10, 2, WIDTH, 50)
        } else if app.panel != Panel::None {
            Rect::new(213, 2, WIDTH, 50)
        } else {
            Rect::new(800 - WIDTH - 10, 2, WIDTH, 50)
        }
    }

    pub fn handle(&mut self, action: Action, app: &App) -> bool {
        match action {
            Action::Meter => (),
            Action::Pointer(_, crate::touch::Phase::Down, x, y)
            | Action::Touch(x, y)
            | Action::Click(x, y)
                if Self::area(app).overlaps(Rect::new(x, y, 1, 1)) => {}
            _ => return false,
        }
        if self.visible {
            self.visible = false;
        } else {
            *self = Self::new(Instant::now());
        }
        true
    }

    pub fn draw(&self, menu: &Menu<'_>, app: &App) {
        if !self.visible || app.escort > 0 {
            return;
        }
        let r = Self::area(app);
        let s = menu.screen;
        s.fill(r, [21, 43, 61, 255]);
        let mint = [107, 235, 191];
        if app.activity.is_some() {
            // Keep the mission title, controls and feedback unobstructed.
            for (i, (x, label)) in [
                (12, "FPS"),
                (123, "Moy."),
                (254, "P95"),
                (375, "Coût"),
                (502, "RAM"),
            ]
            .into_iter()
            .enumerate()
            {
                menu.text(x, 16, SMALL, mint, label);
                menu.text(
                    x + menu.width(SMALL, label) + 8,
                    16,
                    SMALL,
                    [255; 3],
                    &self.values[i],
                );
            }
        } else {
            for (i, label) in LABELS.iter().enumerate() {
                let x = r.x + 85 * i as i32;
                if i != 0 {
                    s.fill(Rect::new(x, 11, 1, 32), [62, 91, 111, 255]);
                }
                menu.center(x + 42, 16, SMALL, [184, 211, 228], label);
                menu.center(
                    x + 42,
                    37,
                    NORMAL,
                    if i == 0 { mint } else { [255; 3] },
                    &self.values[i],
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn live_process_has_resident_memory() {
        assert!(memory().is_some_and(|kib| kib > 0));
    }

    #[test]
    fn current_rss_not_high_water_mark() {
        let status = "Name:\tconsole-ciel\nVmHWM:\t 400000 kB\nVmRSS:\t 123904 kB\n";
        assert_eq!(parse_rss(status), Some(123904));
        assert_eq!(parse_rss("VmRSS: 4 MB"), None);
        assert_eq!(parse_rss("VmHWM: 1 kB"), None);
        let mut w = Window::default();
        assert_eq!(w.finish(SECOND, parse_rss(status))[4], "121.0");
    }
    #[test]
    fn intervals_include_delay_and_p95_uses_nearest_rank() {
        let mut w = Window {
            frames: 21,
            intervals: vec![30.; 18],
            peak: Duration::from_micros(86200),
        };
        w.intervals.extend([100., 60.]);
        assert_eq!(
            w.finish(Duration::from_millis(1050), None),
            ["20.0", "35.0", "60.0", "86.2", "-"]
        );
        assert_eq!(w.finish(SECOND, None), ["Repos", "-", "-", "-", "-"]);
    }
    #[test]
    fn idle_refresh_does_not_inflate_fps_or_create_long_frames() {
        let start = Instant::now();
        let mut m = Meter::new(start);
        for i in 0..30 {
            let t = start + Duration::from_secs_f64(i as f64 / 30.);
            m.record(t, t + Duration::from_millis(4), true);
        }
        assert!(m.refresh(start + SECOND));
        assert_eq!(m.values[..4], ["30.0", "33.3", "33.3", "4.0"]);
        m.record(start + SECOND, start + SECOND, false);
        assert!(m.refresh(start + SECOND * 2));
        assert_eq!(m.values[0], "Repos");
        m.record(
            start + SECOND * 2,
            start + SECOND * 2 + Duration::from_millis(74),
            true,
        );
        assert!(m.refresh(start + SECOND * 3));
        assert_eq!(m.values[..4], ["1.0", "-", "-", "74.0"]);
    }

    #[test]
    fn touch_toggles_without_opening_a_profile_or_consuming_buttons() {
        let dir = crate::tests::Scratch::new();
        let app = App::new(crate::storage::Store(dir.0.join("saves")), true);
        let mut m = Meter::new(Instant::now());
        assert!(m.handle(Action::Touch(100, 30), &app));
        assert!(!m.visible);
        assert!(!m.refresh(Instant::now() + SECOND * 3));
        assert!(!m.handle(Action::Touch(200, 280), &app));
        assert!(m.handle(Action::Click(100, 30), &app));
        assert!(m.visible);
        assert!(m.handle(Action::Meter, &app));
        assert!(!m.visible);
    }
}
