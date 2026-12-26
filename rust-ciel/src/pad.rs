//! Optional SDL2 game controller. Only the main thread owns an open handle.
use crate::{
    app::Action,
    platform::{Rect, Screen},
    world::V,
};
use std::ffi::c_void;
type Handle = *mut c_void;
extern "C" {
    fn SDL_InitSubSystem(flags: u32) -> i32;
    fn SDL_NumJoysticks() -> i32;
    fn SDL_IsGameController(index: i32) -> i32;
    fn SDL_GameControllerOpen(index: i32) -> Handle;
    fn SDL_GameControllerClose(pad: Handle);
    fn SDL_GameControllerGetAttached(pad: Handle) -> i32;
    fn SDL_GameControllerGetButton(pad: Handle, index: i32) -> u8;
    fn SDL_GameControllerGetAxis(pad: Handle, index: i32) -> i16;
}

impl Default for Pad {
    fn default() -> Self {
        Self {
            handle: std::ptr::null_mut(),
            held: 0,
            controls: Default::default(),
            axes: [0; 4],
            testing: false,
            pointer: None,
        }
    }
}
pub struct Pad {
    handle: Handle,
    pub held: u16,
    pub axes: [i16; 4],
    pub testing: bool,
    pub controls: crate::controls::Controls,
    pointer: Option<(i32, i32)>,
}
impl Pad {
    pub fn init(&mut self) {
        self.controls = crate::controls::Controls::load();
        if unsafe { SDL_InitSubSystem(0x2000) } == 0 {
            self.refresh();
        }
    }
    pub fn close(&mut self) {
        if !self.handle.is_null() {
            unsafe { SDL_GameControllerClose(self.handle) }
        }
        self.handle = std::ptr::null_mut();
        self.held = 0;
        self.pointer = None;
    }
    pub fn refresh(&mut self) {
        unsafe {
            if !self.handle.is_null() && SDL_GameControllerGetAttached(self.handle) != 0 {
                return;
            }
            self.close();
            for index in 0..SDL_NumJoysticks() {
                if SDL_IsGameController(index) != 0 {
                    self.handle = SDL_GameControllerOpen(index);
                    if !self.handle.is_null() {
                        break;
                    }
                }
            }
        }
    }
    pub fn connected(&self) -> bool {
        !self.handle.is_null()
    }
    pub fn draw(&self, s: &Screen) {
        if let Some((x, y)) = self.pointer {
            s.fill(Rect::new(x - 6, y - 6, 13, 13), [26, 45, 65, 255]);
            s.fill(Rect::new(x - 4, y - 4, 9, 9), [255, 209, 94, 255]);
        }
    }
    pub fn poll(&mut self, send: impl FnMut(Action)) -> (V, bool, bool) {
        let mut buttons = 0;
        let mut axes = [0; 4];
        if self.connected() {
            for i in [0, 1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14] {
                if unsafe { SDL_GameControllerGetButton(self.handle, i) } != 0 {
                    buttons |= 1 << i;
                }
            }
            axes = std::array::from_fn(|i| unsafe {
                SDL_GameControllerGetAxis(self.handle, i as i32)
            });
            for (axis, bit) in [(4, 5), (5, 15)] {
                if unsafe { SDL_GameControllerGetAxis(self.handle, axis) } > 12000 {
                    buttons |= 1 << bit;
                }
            }
        }
        let (buttons, axes) = self.controls.merge(buttons, axes);
        self.update(buttons, axes, send)
    }
    fn update(
        &mut self,
        mut buttons: u16,
        [x, y, u, v]: [i16; 4],
        mut send: impl FnMut(Action),
    ) -> (V, bool, bool) {
        use Action::*;
        let previous = self.pointer;
        let digital = buttons;
        let old = self.axes;
        self.axes = [x, y, u, v];
        for (i, pressed) in [
            (11, y < -14000),
            (12, y > 14000),
            (13, x < -14000),
            (14, x > 14000),
        ] {
            if pressed {
                buttons |= 1 << i;
            }
        }
        let edge = buttons & !self.held;
        let released = self.held & !buttons;
        self.held = buttons;
        if self.testing {
            self.pointer = None;
            if buttons & 0x50 == 0x50 && edge & 0x50 != 0 {
                send(Back);
            }
            return (
                V::default(),
                false,
                edge != 0 || released != 0 || self.axes != old,
            );
        }
        let delta = |n: i16| {
            if n == 0 {
                0
            } else {
                i32::from(n.signum()) * (1 + i32::from(n.unsigned_abs()) / 3400)
            }
        };
        if edge & 0x7800 != 0 {
            self.pointer = None;
        } else if delta(u) != 0 || delta(v) != 0 {
            let (a, b) = self.pointer.unwrap_or((400, 240));
            self.pointer = Some(((a + delta(u)).clamp(0, 799), (b + delta(v)).clamp(0, 479)));
        }
        for (i, action) in [
            (0, self.pointer.map_or(PadAccept, |(a, b)| Click(a, b))),
            (1, Back),
            (2, Erase),
            (3, Help),
            (4, Select),
            (6, PauseKey),
            (11, Vertical(false)),
            (12, Vertical(true)),
            (13, Cursor(false)),
            (14, Cursor(true)),
        ] {
            if edge & (1 << i) != 0 {
                send(action);
            }
        }
        let on = |i: u32| ((digital >> i) & 1) as f32;
        let axis = |buttons: f32, value: i16| {
            if buttons != 0. {
                buttons
            } else {
                (value as f32 / 28000.).clamp(-1., 1.)
            }
        };
        (
            V(axis(on(14) - on(13), x), axis(on(12) - on(11), y)),
            buttons & 0x8620 != 0,
            edge != 0 || previous != self.pointer,
        )
    }
}
#[test]
fn pad_edges_pointer_and_sprint() {
    let mut pad = Pad::default();
    let mut out = vec![];
    for _ in 0..2 {
        let (dir, fast, _) = pad.update((1 << 10) | 1, [30000, 0, 0, 0], |a| out.push(a));
        assert_eq!(dir, V(1., 0.));
        assert!(fast);
    }
    assert_eq!(out, [Action::PadAccept, Action::Cursor(true)]);
    pad.update(0, [0, 0, 32000, 0], |_| {});
    pad.update(1, [0; 4], |a| assert_eq!(a, Action::Click(410, 240)));
}
#[test]
fn controller_test_swallows_presses_until_exit_chord() {
    let mut pad = Pad {
        testing: true,
        ..Default::default()
    };
    let mut actions = vec![];
    for bits in [1, 2, 4, 8, 16, 32, 64, 1 << 15, 0x50, 0x50] {
        let (dir, fast, _) = pad.update(bits, [15000, 0, 18000, 0], |a| actions.push(a));
        assert_eq!(dir, V::default());
        assert!(!fast);
    }
    assert_eq!(actions, [Action::Back]);
    pad.testing = false;
    let (dir, fast, _) = pad.update(1 << 15, [14000, 0, 0, 0], |_| {});
    assert_eq!(dir, V(0.5, 0.));
    assert!(fast);
}
