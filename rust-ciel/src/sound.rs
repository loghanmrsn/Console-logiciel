//! One existing interface sound, queued only on an explicit confirmation.
#[repr(C)]
struct Spec {
    freq: i32,
    format: u16,
    channels: u8,
    silence: u8,
    samples: u16,
    padding: u16,
    size: u32,
    callback: *const (),
    userdata: *mut (),
}
extern "C" {
    fn SDL_InitSubSystem(flags: u32) -> i32;
    fn SDL_OpenAudioDevice(
        name: *const u8,
        capture: i32,
        want: *const Spec,
        got: *mut Spec,
        changes: i32,
    ) -> u32;
    fn SDL_CloseAudioDevice(device: u32);
    fn SDL_PauseAudioDevice(device: u32, pause: i32);
    fn SDL_QueueAudio(device: u32, data: *const u8, len: u32) -> i32;
    fn SDL_ClearQueuedAudio(device: u32);
}
#[derive(Default)]
pub struct Sound(u32);
impl Sound {
    pub fn set(&mut self, enabled: bool) -> bool {
        if !enabled {
            if self.0 != 0 {
                unsafe { SDL_CloseAudioDevice(self.0) }
                self.0 = 0;
            }
            return true;
        }
        if self.0 == 0 {
            unsafe {
                if SDL_InitSubSystem(0x10) != 0 {
                    return false;
                }
                let spec = Spec {
                    freq: 22050,
                    format: 0x8010,
                    channels: 1,
                    samples: 512,
                    ..std::mem::zeroed()
                };
                self.0 = SDL_OpenAudioDevice(std::ptr::null(), 0, &spec, std::ptr::null_mut(), 0);
                if self.0 == 0 {
                    return false;
                }
                SDL_PauseAudioDevice(self.0, 0);
            }
        }
        true
    }
    pub fn confirm(&self) {
        if self.0 == 0 {
            return;
        }
        // Project PCM, mono S16LE, 22050 Hz. The canonical WAV header is 44 bytes.
        let pcm = &include_bytes!("../assets/confirm.wav")[44..];
        unsafe {
            SDL_ClearQueuedAudio(self.0);
            SDL_QueueAudio(self.0, pcm.as_ptr(), pcm.len() as u32);
        }
    }
}
impl Drop for Sound {
    fn drop(&mut self) {
        self.set(false);
    }
}
