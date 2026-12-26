//! SDL 2 and libpng 1.6 subset for Linux and Windows. No Cargo registry or build scripts required.
//! All native handles stay on the main thread. SDL owns textures via the renderer.
use crate::app::Action;
use crate::touch::{Id, Phase, MOUSE};
use crate::world::V;
use std::ffi::{c_char, c_int, c_void, CStr};
use std::ptr::{null, null_mut};
type Handle = *mut c_void;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }
    pub fn moved(self, x: i32, y: i32) -> Self {
        Self { x, y, ..self }
    }
    pub fn overlaps(self, b: Self) -> bool {
        self.x < b.x + b.w && self.y < b.y + b.h && self.x + self.w > b.x && self.y + self.h > b.y
    }
}
#[repr(C)]
#[derive(Default)]
struct KeyEvent {
    kind: u32,
    timestamp: u32,
    window: u32,
    state: u8,
    repeat: u8,
    padding: u16,
    scancode: i32,
    key: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
struct TextInput {
    kind: u32,
    timestamp: u32,
    window: u32,
    text: [u8; 32],
}
#[repr(C)]
#[derive(Copy, Clone)]
struct MouseButton {
    kind: u32,
    timestamp: u32,
    window: u32,
    which: u32,
    button: u8,
    state: u8,
    clicks: u8,
    padding: u8,
    x: i32,
    y: i32,
}
// Prefix of SDL_TouchFingerEvent. SDL scales normalized touch coordinates
// to the same logical viewport as mouse positions (including letterboxing).
#[repr(C)]
#[derive(Copy, Clone)]
struct Finger {
    kind: u32,
    timestamp: u32,
    touch_id: i64,
    finger_id: i64,
    x: f32,
    y: f32,
}

#[repr(C)]
union Event {
    finger: Finger,
    mouse: MouseButton,
    text: TextInput,
    // SDL_Event is a 56-byte union with pointer alignment on 64-bit targets.
    storage: [u64; 7],
    kind: u32,
}
// SDL_RendererInfo, queried once at startup.
#[repr(C)]
struct RendererInfo {
    name: *const c_char,
    flags: u32,
    count: u32,
    formats: [u32; 16],
    max_width: i32,
    max_height: i32,
}
#[cfg_attr(
    unix,
    link(name = "libSDL2-2.0.so.0", kind = "dylib", modifiers = "+verbatim")
)]
#[cfg_attr(windows, link(name = "SDL2", kind = "dylib"))]
extern "C" {
    fn SDL_SetRenderTarget(renderer: Handle, texture: Handle) -> i32;
    fn SDL_GetRendererInfo(renderer: Handle, info: *mut RendererInfo) -> i32;
    fn SDL_GetWindowPixelFormat(window: Handle) -> u32;
    #[cfg(windows)]
    fn SDL_SetMainReady();
    #[cfg(windows)]
    fn SDL_SetHint(key: *const c_char, value: *const c_char) -> i32;
    fn SDL_Init(flags: u32) -> i32;
    fn SDL_Quit();
    fn SDL_GetError() -> *const c_char;
    fn SDL_CreateWindow(title: *const c_char, x: i32, y: i32, w: i32, h: i32, flags: u32)
        -> Handle;
    fn SDL_SetWindowFullscreen(window: Handle, flags: u32) -> i32;
    fn SDL_SetWindowMinimumSize(window: Handle, w: i32, h: i32);
    fn SDL_GetDisplayBounds(display: i32, rect: *mut Rect) -> i32;
    fn SDL_GetWindowDisplayIndex(window: Handle) -> i32;
    fn SDL_DestroyWindow(window: Handle);
    fn SDL_CreateRenderer(window: Handle, index: i32, flags: u32) -> Handle;
    fn SDL_DestroyRenderer(renderer: Handle);
    fn SDL_RenderSetLogicalSize(renderer: Handle, w: i32, h: i32) -> i32;
    fn SDL_CreateTexture(renderer: Handle, format: u32, access: i32, w: i32, h: i32) -> Handle;
    fn SDL_DestroyTexture(texture: Handle);
    fn SDL_UpdateTexture(texture: Handle, area: *const Rect, pixels: *const u8, pitch: i32) -> i32;
    fn SDL_SetTextureBlendMode(texture: Handle, blend: i32) -> i32;
    fn SDL_SetTextureScaleMode(texture: Handle, mode: i32) -> i32;
    fn SDL_StartTextInput();
    fn SDL_SetTextureAlphaMod(texture: Handle, alpha: u8) -> i32;
    fn SDL_SetTextureColorMod(texture: Handle, r: u8, g: u8, b: u8) -> i32;
    fn SDL_SetRenderDrawBlendMode(renderer: Handle, mode: i32) -> i32;
    fn SDL_RenderFillRect(renderer: Handle, rect: *const Rect) -> i32;
    fn SDL_SetRenderDrawColor(renderer: Handle, r: u8, g: u8, b: u8, a: u8) -> i32;
    fn SDL_RenderClear(renderer: Handle) -> i32;
    fn SDL_RenderCopyEx(
        renderer: Handle,
        texture: Handle,
        src: *const Rect,
        dst: *const Rect,
        angle: f64,
        center: *const c_void,
        flip: i32,
    ) -> i32;
    fn SDL_RenderCopy(renderer: Handle, texture: Handle, src: *const Rect, dst: *const Rect)
        -> i32;
    fn SDL_RenderSetClipRect(renderer: Handle, rect: *const Rect) -> i32;
    fn SDL_RenderPresent(renderer: Handle);
    fn SDL_PollEvent(event: *mut Event) -> i32;
    fn SDL_GetKeyboardState(count: *mut c_int) -> *const u8;
    fn SDL_GetScancodeFromKey(key: i32) -> i32;
}

// png_image from the simplified read API (png.h).
#[repr(C)]
struct Png {
    opaque: Handle,
    version: u32,
    width: u32,
    height: u32,
    format: u32,
    flags: u32,
    colormap_entries: u32,
    warning_or_error: u32,
    message: [c_char; 64],
}
#[cfg_attr(
    unix,
    link(name = "libpng16.so.16", kind = "dylib", modifiers = "+verbatim")
)]
#[cfg_attr(windows, link(name = "png16", kind = "static"))]
extern "C" {
    fn png_image_begin_read_from_memory(image: *mut Png, bytes: *const u8, len: usize) -> i32;
    fn png_image_finish_read(
        image: *mut Png,
        background: *const u8,
        pixels: *mut u8,
        stride: i32,
        map: *mut u8,
    ) -> i32;
    fn png_image_free(image: *mut Png);
}
// Static libpng depends on zlib on Windows.
#[cfg(windows)]
#[link(name = "z", kind = "static")]
extern "C" {}
impl Drop for Png {
    fn drop(&mut self) {
        unsafe { png_image_free(self) }
    }
}
fn error() -> String {
    unsafe {
        CStr::from_ptr(SDL_GetError())
            .to_string_lossy()
            .into_owned()
    }
}
fn check(status: i32) -> Result<(), String> {
    if status < 0 {
        Err(error())
    } else {
        Ok(())
    }
}
// This owned buffer contains no SDL handles and can be prepared off-thread.
pub struct Pixels {
    w: i32,
    h: i32,
    buf: Vec<u8>,
}
impl Pixels {
    // Crop only fully transparent padding. RGBA and BGRA both store alpha last.
    pub fn ink(&self, cell: Rect) -> Rect {
        let (mut l, mut r, mut t, mut b) = (cell.w, 0, cell.h, 0);
        for y in 0..cell.h {
            let start = (((cell.y + y) * self.w + cell.x) * 4) as usize;
            let row = &self.buf[start..start + cell.w as usize * 4];
            for (x, pixel) in row.chunks_exact(4).enumerate() {
                if pixel[3] != 0 {
                    l = l.min(x as i32);
                    r = r.max(x as i32 + 1);
                    t = t.min(y);
                    b = y + 1;
                }
            }
        }
        Rect::new(cell.x + l, cell.y + t, (r - l).max(0), (b - t).max(0))
    }
    pub fn decode(data: &[u8], bgra: bool) -> Result<Self, String> {
        unsafe {
            let mut png: Png = std::mem::zeroed();
            png.version = 1;
            if png_image_begin_read_from_memory(&mut png, data.as_ptr(), data.len()) == 0 {
                return Err("En-tête PNG illisible".into());
            }
            png.format = if bgra { 0x13 } else { 3 }; // PNG_FORMAT_BGRA or PNG_FORMAT_RGBA
            let (w, h) = (png.width as i32, png.height as i32);
            if !(1..=2048).contains(&w) || !(1..=2048).contains(&h) {
                return Err("Taille de texture invalide".into());
            }
            let mut buf = vec![0u8; (w * h * 4) as usize];
            if png_image_finish_read(&mut png, null(), buf.as_mut_ptr(), 0, null_mut()) == 0 {
                return Err(CStr::from_ptr(png.message.as_ptr())
                    .to_string_lossy()
                    .into_owned());
            }
            Ok(Self { w, h, buf })
        }
    }
}

pub struct Screen {
    pub bgra: bool,
    pub(crate) pad: std::cell::RefCell<crate::pad::Pad>,
    contacts: std::cell::RefCell<[Option<Id>; 10]>,
    focused: std::cell::Cell<bool>,
    window: Handle,
    renderer: Handle,
}
pub struct Texture(Handle, pub Rect);

impl Texture {
    pub fn alpha(&self, a: u8) {
        unsafe {
            SDL_SetTextureAlphaMod(self.0, a);
        }
    }
    pub fn opaque(self) -> Result<Self, String> {
        unsafe {
            check(SDL_SetTextureBlendMode(self.0, 0))?;
        }
        Ok(self)
    }
    pub fn tint(&self, [r, g, b]: [u8; 3]) {
        unsafe {
            SDL_SetTextureColorMod(self.0, r, g, b);
        }
    }
}

impl Screen {
    pub fn open() -> Result<Self, String> {
        unsafe {
            #[cfg(windows)]
            {
                SDL_SetMainReady();
                SDL_SetHint(
                    c"SDL_WINDOWS_DPI_AWARENESS".as_ptr(),
                    c"permonitorv2".as_ptr(),
                );
            }
            check(SDL_Init(0x20))?; // SDL_INIT_VIDEO
            let mut s = Self {
                window: null_mut(),
                bgra: false,
                pad: Default::default(),
                contacts: Default::default(),
                focused: std::cell::Cell::new(true),
                renderer: null_mut(),
            };
            let center = 0x2fff0000;
            s.window = SDL_CreateWindow(
                c"Console CIEL".as_ptr(),
                center,
                center,
                800,
                480,
                0x04 | 0x20,
            );
            if s.window.is_null() {
                return Err(error());
            }
            SDL_SetWindowMinimumSize(s.window, 480, 288);
            s.renderer = SDL_CreateRenderer(s.window, -1, 0);
            if s.renderer.is_null() {
                return Err(error());
            }
            // Match the native channel order for software blits. Let GPU
            // renderers keep their existing RGBA upload path.
            let mut info: RendererInfo = std::mem::zeroed();
            s.bgra = SDL_GetRendererInfo(s.renderer, &mut info) == 0
                && info.flags & 1 != 0
                && matches!(SDL_GetWindowPixelFormat(s.window), 0x16161804 | 0x16362004);
            check(SDL_RenderSetLogicalSize(s.renderer, 800, 480))?;
            check(SDL_SetRenderDrawBlendMode(s.renderer, 1))?;
            s.pad.get_mut().init();
            SDL_StartTextInput();
            Ok(s)
        }
    }
    pub fn fullscreen(&self, enabled: bool) -> Result<(), String> {
        unsafe {
            check(SDL_SetWindowFullscreen(
                self.window,
                if enabled { 0x1001 } else { 0 },
            ))
        }
    }
    // On the Pi panel, avoid losing the bottom controls to desktop decorations.
    pub fn compact_screen(&self) -> bool {
        let mut bounds = Rect::default();
        unsafe {
            let display = SDL_GetWindowDisplayIndex(self.window);
            display >= 0
                && SDL_GetDisplayBounds(display, &mut bounds) == 0
                && (bounds.w <= 800 || bounds.h <= 480)
        }
    }

    // Software renderer only. Store a single opaque patch at the logical
    // resolution. A GPU can scale the original directly, without a second pass.
    pub fn ground_target(&self, w: i32, h: i32) -> Option<Texture> {
        if !self.bgra {
            return None;
        }
        unsafe {
            let target = SDL_CreateTexture(self.renderer, 0x16362004, 2, w, h);
            if target.is_null() {
                return None;
            }
            if SDL_SetTextureBlendMode(target, 0) != 0 {
                SDL_DestroyTexture(target);
                return None;
            }
            Some(Texture(target, Rect::new(0, 0, w, h)))
        }
    }
    pub fn resample(&self, source: &Texture, area: Rect, target: &Texture) -> Result<bool, String> {
        unsafe {
            if SDL_SetRenderTarget(self.renderer, target.0) != 0 {
                return Ok(false);
            }
            let ok = SDL_RenderCopy(self.renderer, source.0, &area, &target.1) == 0;
            // Restore the logical viewport even if the intermediate copy failed.
            check(SDL_SetRenderTarget(self.renderer, null_mut()))?;
            Ok(ok)
        }
    }
    pub fn release(&self, texture: Texture) {
        unsafe { SDL_DestroyTexture(texture.0) }
    }
    // A single white mask is reused at all sizes for sticks, buttons and drags.
    pub fn disc(&self) -> Result<Texture, String> {
        let mut buf = vec![255; 128 * 128 * 4];
        for (i, px) in buf.chunks_exact_mut(4).enumerate() {
            let distance = V((i % 128) as f32 - 63.5, (i / 128) as f32 - 63.5).length();
            px[3] = ((63.5 - distance) * 255.) as u8;
        }
        self.upload(
            Pixels {
                w: 128,
                h: 128,
                buf,
            },
            true,
        )
    }
    pub fn texture(&self, data: &[u8], smooth: bool) -> Result<Texture, String> {
        self.upload(Pixels::decode(data, self.bgra)?, smooth)
    }
    pub fn upload(&self, pixels: Pixels, smooth: bool) -> Result<Texture, String> {
        let Pixels { w, h, buf } = pixels;
        unsafe {
            let format = if self.bgra { 0x16362004 } else { 0x16762004 };
            let t = SDL_CreateTexture(self.renderer, format, 0, w, h);
            if t.is_null() {
                return Err(error());
            }
            if let Err(reason) = check(SDL_UpdateTexture(t, null(), buf.as_ptr(), 4 * w))
                .and_then(|_| check(SDL_SetTextureBlendMode(t, 1)))
                .and_then(|_| check(SDL_SetTextureScaleMode(t, i32::from(smooth))))
            {
                SDL_DestroyTexture(t);
                return Err(reason);
            }
            Ok(Texture(t, Rect::new(0, 0, w, h)))
        }
    }
    pub fn clear(&self) {
        unsafe {
            SDL_SetRenderDrawColor(self.renderer, 243, 245, 247, 255);
            SDL_RenderClear(self.renderer);
        }
    }
    pub fn fill(&self, area: Rect, [r, g, b, a]: [u8; 4]) {
        unsafe {
            SDL_SetRenderDrawColor(self.renderer, r, g, b, a);
            SDL_RenderFillRect(self.renderer, &area);
        }
    }
    pub fn clip(&self, area: Option<&Rect>) {
        unsafe {
            SDL_RenderSetClipRect(self.renderer, area.map_or(null(), |r| r));
        }
    }
    pub fn upside_down(&self, t: &Texture, src: Rect, dst: Rect) {
        unsafe {
            SDL_RenderCopyEx(self.renderer, t.0, &src, &dst, 180., null(), 0);
        }
    }
    pub fn draw(&self, t: &Texture, src: Rect, dst: Rect) {
        unsafe {
            SDL_RenderCopy(self.renderer, t.0, &src, &dst);
        }
    }
    pub fn draw_pointer(&self) {
        self.pad.borrow().draw(self);
    }
    pub fn present(&self) {
        unsafe { SDL_RenderPresent(self.renderer) }
    }
    fn contact(&self, id: Id, phase: Phase) -> bool {
        let mut slots = self.contacts.borrow_mut();
        if let Some(slot) = slots.iter_mut().find(|s| **s == Some(id)) {
            if phase == Phase::Up {
                *slot = None;
            }
            return phase != Phase::Down;
        }
        if phase == Phase::Down {
            if let Some(slot) = slots.iter_mut().find(|s| s.is_none()) {
                *slot = Some(id);
                return true;
            }
        }
        false
    }
    pub fn input(&self, mut send: impl FnMut(Action)) -> (V, bool, bool) {
        unsafe {
            let mut e = Event { storage: [0; 7] };
            // A press and release may both arrive between two rendered frames.
            let mut pressed = [false; 512]; // SDL_NUM_SCANCODES
            let mut changed = false;
            while SDL_PollEvent(&mut e) != 0 {
                // No hover effects. Window changes, redraw requests and actions
                // invalidate the frame, motion and synthetic duplicates do not.
                let mut dispatch = |action| {
                    changed = true;
                    send(action);
                };
                match e.kind {
                    0x200 => {
                        let code = (&e as *const Event).cast::<u8>().add(12).read();
                        if matches!(code, 7 | 9 | 12 | 13) {
                            self.focused.set(matches!(code, 9 | 12));
                            if code == 13 || code == 7 {
                                self.contacts.borrow_mut().fill(None);
                                dispatch(Action::Release);
                            }
                        }
                        changed = true;
                    }
                    0x653 | 0x654 => self.pad.borrow_mut().refresh(),
                    0x2000 | 0x2001 => changed = true,
                    0x100 => dispatch(Action::Close),
                    // Motion and button records share the x/y offsets in SDL2.
                    // Exclude synthetic touch/mouse copies in either direction.
                    0x400..=0x402
                        if e.mouse.which != u32::MAX
                            && (e.kind == 0x400 || e.mouse.button == 1) =>
                    {
                        let phase = match e.kind {
                            0x401 => Phase::Down,
                            0x402 => Phase::Up,
                            _ => Phase::Move,
                        };
                        if self.contact(MOUSE, phase) {
                            changed |= phase == Phase::Down;
                            send(Action::Pointer(MOUSE, phase, e.mouse.x, e.mouse.y));
                        }
                    }
                    0x700..=0x702 if e.finger.touch_id != -1 => {
                        let f = e.finger;
                        let id = Id(f.touch_id, f.finger_id);
                        let phase = match f.kind {
                            0x700 => Phase::Down,
                            0x701 => Phase::Up,
                            _ => Phase::Move,
                        };
                        if self.contact(id, phase) {
                            changed |= phase == Phase::Down;
                            send(Action::Pointer(
                                id,
                                phase,
                                (f.x * 800.).floor() as i32,
                                (f.y * 480.).floor() as i32,
                            ));
                        }
                    }
                    0x303 => {
                        // SDL_TEXTINPUT uses UTF-8 in the active keyboard layout.
                        let bytes = e.text.text;
                        let len = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
                        if let Ok(text) = std::str::from_utf8(&bytes[..len]) {
                            for c in text.chars() {
                                dispatch(Action::Text(c));
                            }
                        }
                    }
                    0x300 => {
                        let key = &*((&e as *const Event).cast::<KeyEvent>());
                        if key.repeat != 0 && key.key != 8 {
                            continue;
                        }
                        if let Some(slot) = pressed.get_mut(key.scancode as usize) {
                            *slot = true;
                        }
                        match key.key {
                            13 | 1073741912 => dispatch(Action::Confirm),
                            32 => dispatch(Action::Space),
                            8 => dispatch(Action::Erase),
                            1073741882 => dispatch(Action::Help), // F1
                            1073741891 => dispatch(Action::Discard), // F10, only after a failed save
                            1073741892 => dispatch(Action::Fullscreen),
                            1073741905 => dispatch(Action::Vertical(true)),
                            1073741906 => dispatch(Action::Vertical(false)),
                            27 => dispatch(Action::Back),
                            112 => dispatch(Action::PauseKey),
                            1073741904 => dispatch(Action::Cursor(false)),
                            113 | 122 => dispatch(Action::Previous),
                            1073741903 => dispatch(Action::Cursor(true)),
                            9 | 100 | 115 => dispatch(Action::Next),
                            _ => (),
                        }
                    }
                    _ => (),
                }
            }
            if !self.focused.get() {
                return (V::default(), false, changed);
            }
            let (stick, sprint, pad_changed) = self.pad.borrow_mut().poll(send);
            let mut count = 0;
            let states = SDL_GetKeyboardState(&mut count);
            let held = |sc: i32| {
                sc > 0
                    && sc < count
                    && (pressed.get(sc as usize) == Some(&true) || *states.add(sc as usize) != 0)
            };
            let down = |arrow, letter: u8| {
                i32::from(held(arrow) || held(SDL_GetScancodeFromKey(letter as i32)))
            };
            (
                stick
                    + V(
                        (down(79, b'd') - down(80, b'q')) as f32,
                        (down(81, b's') - down(82, b'z')) as f32,
                    ),
                sprint || held(225) || held(229),
                changed || pad_changed,
            )
        }
    }
}
impl Drop for Screen {
    fn drop(&mut self) {
        unsafe {
            self.pad.get_mut().close();
            if !self.renderer.is_null() {
                SDL_DestroyRenderer(self.renderer)
            }
            if !self.window.is_null() {
                SDL_DestroyWindow(self.window)
            }
            SDL_Quit()
        }
    }
}

#[test]
fn simulated_touch_and_its_mouse_copy_type_only_once() {
    // Use the SDL event queue without creating a real window or requiring X11.
    extern "C" {
        fn SDL_PushEvent(event: *mut Event) -> i32;
    }
    unsafe {
        #[cfg(windows)]
        SDL_SetMainReady();
        check(SDL_Init(0x4000)).unwrap()
    }; // SDL_INIT_EVENTS
    let screen = Screen {
        window: null_mut(),
        bgra: false,
        pad: Default::default(),
        contacts: Default::default(),
        focused: std::cell::Cell::new(true),
        renderer: null_mut(),
    };
    let dir = crate::tests::Scratch::new();
    let mut app = crate::app::App::new(crate::storage::Store(dir.0.join("saves")), true);
    let send = |mut e: Event| assert_eq!(unsafe { SDL_PushEvent(&mut e) }, 1);
    // Mouse movement, button up and the mouse copy of touch are inert.
    for kind in [0x400, 0x402, 0x702, 0x701] {
        let mut e = Event { storage: [0; 7] };
        e.kind = kind;
        send(e);
    }
    assert!(!screen.input(|_| panic!("unexpected action")).2);
    let mut expose = Event { storage: [0; 7] };
    expose.kind = 0x200;
    send(expose);
    assert!(screen.input(|_| panic!("unexpected action")).2);
    // Jeux, Maj, Z, o, é and Valider. A held press also sends motion and up.
    let tap = |app: &mut crate::app::App, x: i32, y: i32| {
        for kind in [0x700, 0x702, 0x701] {
            let mut e = Event { storage: [0; 7] };
            e.finger = Finger {
                kind,
                timestamp: 0,
                touch_id: 1,
                finger_id: 2,
                x: x as f32 / 800.,
                y: y as f32 / 480.,
            };
            send(e);
        }
        let mut copy = Event { storage: [0; 7] };
        copy.mouse = MouseButton {
            kind: 0x401,
            timestamp: 0,
            window: 1,
            which: u32::MAX,
            button: 1,
            state: 1,
            clicks: 1,
            padding: 0,
            x,
            y,
        };
        send(copy);
        screen.input(|action| app.action(action));
    };
    for (x, y) in [
        (240, 405),
        (80, 440),
        (130, 230),
        (670, 230),
        (232, 386),
        (690, 445),
    ] {
        tap(&mut app, x, y);
    }
    assert_eq!(app.page, crate::app::Page::Play);
    assert_eq!(app.profile().unwrap().name, "Zoé");
    app.game.restore(V(560., 1310.), crate::world::Face::Up);
    tap(&mut app, 400, 90);
    assert_eq!(app.game.stay.zone, crate::rooms::Zone::Hardware);

    use crate::{
        rooms::Zone,
        tests::{HTML_STEPS, RAM_STEPS},
        world::Face,
    };
    for (zone, x, y, steps) in [
        (Zone::Hardware, 376., 532., RAM_STEPS),
        (Zone::Web, 400., 555., HTML_STEPS),
    ] {
        if zone == Zone::Web {
            app.game.restore(V(3690., 994.), Face::Up);
            tap(&mut app, 400, 90);
        }
        assert_eq!(app.game.stay.zone, zone);
        app.game.restore(V(x, y), Face::Up);
        tap(&mut app, 400, 90);
        for _ in 0..2 {
            for (i, &(x, y)) in steps.iter().enumerate() {
                tap(&mut app, x, y);
                let a = app.activity.as_ref().unwrap();
                if zone == Zone::Hardware && (i == 12 || i == 16) {
                    assert!(a.error && !a.won);
                    let b = a.bench.as_ref().unwrap();
                    assert!(!b.checked && !b.slots[0].seated());
                    if i == 12 {
                        assert_eq!(b.slots[0].part, crate::bench::Part::Empty);
                    }
                }
                if zone == Zone::Web && i == 2 {
                    assert!(a.message.contains("</h1>") && !a.won);
                }
            }
            assert!(app.activity.as_ref().unwrap().won);
            tap(&mut app, 620, 405);
            assert!(!app.activity.as_ref().unwrap().won);
        }
        tap(&mut app, 710, 35);
        assert!(app.activity.is_none());
        app.game.restore(V(700., 815.), Face::Down);
        tap(&mut app, 400, 90);
        assert_eq!(app.game.stay.zone, Zone::Place);
        assert_eq!(
            app.game.pos,
            if zone == Zone::Web {
                V(3690., 1053.)
            } else {
                V(560., 1356.)
            }
        );
    }
    // One SDL queue / two touch devices. Reusing the same finger number
    // must not let one controller release the other.
    app.touch.options.enabled = true;
    let push = |device, kind, x, y| {
        let mut e = Event { storage: [0; 7] };
        e.finger = Finger {
            kind,
            timestamp: 0,
            touch_id: device,
            finger_id: 31,
            x: x as f32 / 800.,
            y: y as f32 / 480.,
        };
        send(e);
    };
    push(1, 0x700, 101, 359);
    push(1, 0x702, 154, 359);
    push(2, 0x700, 694, 298);
    screen.input(|e| app.action(e));
    assert!(app.touch.direction().0 > 0.95 && app.touch.keys[2].is_some());
    push(2, 0x701, 710, 300);
    screen.input(|e| app.action(e));
    assert!(app.touch.direction().0 > 0.95 && app.touch.keys[2].is_none());
    push(2, 0x700, 694, 298);
    let mut focus = Event { storage: [0; 7] };
    focus.kind = 0x200;
    unsafe {
        focus.storage[1] = 13 << 32;
    } // SDL_WINDOWEVENT_FOCUS_LOST
    send(focus);
    push(1, 0x702, 71, 359);
    push(2, 0x701, 694, 298);
    screen.input(|e| app.action(e));
    assert_eq!(app.touch.direction(), V::default());
    assert_eq!(app.touch.keys, [None; 4]);
}

#[test]
fn software_channel_order_preserves_pixel_art() {
    let png = include_bytes!("../assets/walk.png");
    let rgba = Pixels::decode(png, false).unwrap();
    let bgra = Pixels::decode(png, true).unwrap();
    assert_eq!(rgba.buf.len(), bgra.buf.len());
    for (a, b) in rgba.buf.chunks_exact(4).zip(bgra.buf.chunks_exact(4)) {
        assert_eq!([a[2], a[1], a[0], a[3]], b);
    }
}
