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
            pointer: None,
        }
    }
}
pub struct Pad {
    handle: Handle,
    held: u16,
    pointer: Option<(i32, i32)>,
}
impl Pad {
    pub fn init(&mut self) {
        if unsafe { SDL_InitSubSystem(0x2000) } == 0 {
            self.refresh();
        }
    }
    pub fn close(&mut self) {
        if !self.handle.is_null() {
            unsafe { SDL_GameControllerClose(self.handle) }
        }
        *self = Self::default();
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
    pub fn draw(&self, s: &Screen) {
        if let Some((x, y)) = self.pointer {
            s.fill(Rect::new(x - 6, y - 6, 13, 13), [26, 45, 65, 255]);
            s.fill(Rect::new(x - 4, y - 4, 9, 9), [255, 209, 94, 255]);
        }
    }
    pub fn poll(&mut self, send: impl FnMut(Action)) -> (V, bool, bool) {
        if self.handle.is_null() {
            return (V::default(), false, false);
        }
        let mut buttons = 0;
        for i in [0, 1, 2, 3, 6, 9, 10, 11, 12, 13, 14] {
            if unsafe { SDL_GameControllerGetButton(self.handle, i) } != 0 {
                buttons |= 1 << i;
            }
        }
        let axes =
            std::array::from_fn(|i| unsafe { SDL_GameControllerGetAxis(self.handle, i as i32) });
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
        self.held = buttons;
        let delta = |n: i16| {
            if n.unsigned_abs() < 9000 {
                0
            } else {
                n as i32 / 3200
            }
        };
        if edge & 0x7800 != 0 {
            self.pointer = None;
        } else if delta(u) != 0 || delta(v) != 0 {
            let (a, b) = self.pointer.unwrap_or((400, 240));
            self.pointer = Some(((a + delta(u)).clamp(0, 799), (b + delta(v)).clamp(0, 479)));
        }
        for (i, action) in [
            (0, self.pointer.map_or(Confirm, |(a, b)| Click(a, b))),
            (1, Back),
            (2, Erase),
            (3, Help),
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
        let on = |i: u32| ((buttons >> i) & 1) as f32;
        (
            V(on(14) - on(13), on(12) - on(11)),
            buttons & 0x600 != 0,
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
    assert_eq!(out, [Action::Confirm, Action::Cursor(true)]);
    pad.update(0, [0, 0, 32000, 0], |_| {});
    pad.update(1, [0; 4], |a| assert_eq!(a, Action::Click(410, 240)));
}
