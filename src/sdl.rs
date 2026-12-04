use super::*;
use crate::{audio::RATE, input::*};
use std::{
    ffi::{c_char, c_int, c_void},
    ptr::null_mut,
};

#[repr(C)]
struct Rect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}
#[repr(C)]
struct AudioSpec {
    freq: c_int,
    format: u16,
    channels: u8,
    silence: u8,
    samples: u16,
    padding: u16,
    size: u32,
    callback: usize,
    userdata: usize,
}
#[link(name = "libSDL2-2.0.so.0", kind = "dylib", modifiers = "+verbatim")]
unsafe extern "C" {
    fn SDL_Init(flags: u32) -> c_int;
    fn SDL_InitSubSystem(flags: u32) -> c_int;
    fn SDL_Quit();
    fn SDL_CreateWindow(
        title: *const c_char,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        flags: u32,
    ) -> *mut c_void;
    fn SDL_DestroyWindow(win: *mut c_void);
    fn SDL_GetWindowFlags(win: *mut c_void) -> u32;
    fn SDL_SetWindowFullscreen(win: *mut c_void, flags: u32) -> i32;
    fn SDL_SetWindowSize(win: *mut c_void, w: i32, h: i32);
    fn SDL_SetWindowPosition(win: *mut c_void, x: i32, y: i32);
    fn SDL_GetWindowSize(win: *mut c_void, w: *mut i32, h: *mut i32);
    fn SDL_CreateRenderer(win: *mut c_void, index: i32, flags: u32) -> *mut c_void;
    fn SDL_DestroyRenderer(r: *mut c_void);
    fn SDL_CreateTexture(r: *mut c_void, format: u32, access: i32, w: i32, h: i32) -> *mut c_void;
    fn SDL_DestroyTexture(t: *mut c_void);
    fn SDL_UpdateTexture(t: *mut c_void, r: *const Rect, data: *const c_void, pitch: i32) -> i32;
    fn SDL_RenderClear(r: *mut c_void) -> i32;
    fn SDL_RenderCopy(r: *mut c_void, t: *mut c_void, from: *const Rect, to: *const Rect) -> i32;
    fn SDL_RenderPresent(r: *mut c_void);
    fn SDL_PollEvent(e: *mut c_void) -> i32;
    fn SDL_GetKeyboardState(n: *mut i32) -> *const u8;
    fn SDL_GetMouseState(x: *mut i32, y: *mut i32) -> u32;
    fn SDL_NumJoysticks() -> i32;
    fn SDL_JoystickGetDeviceInstanceID(i: i32) -> i32;
    fn SDL_GameControllerGetJoystick(p: *mut c_void) -> *mut c_void;
    fn SDL_JoystickInstanceID(p: *mut c_void) -> i32;
    fn SDL_IsGameController(i: i32) -> i32;
    fn SDL_GameControllerOpen(i: i32) -> *mut c_void;
    fn SDL_GameControllerClose(p: *mut c_void);
    fn SDL_GameControllerGetAttached(p: *mut c_void) -> i32;
    fn SDL_GameControllerGetButton(p: *mut c_void, b: i32) -> u8;
    fn SDL_GameControllerGetAxis(p: *mut c_void, a: i32) -> i16;
    fn SDL_OpenAudioDevice(
        device: *const c_char,
        capture: i32,
        want: *const AudioSpec,
        got: *mut AudioSpec,
        changes: i32,
    ) -> u32;
    fn SDL_PauseAudioDevice(dev: u32, pause: i32);
    fn SDL_QueueAudio(dev: u32, buf: *const c_void, len: u32) -> i32;
    fn SDL_GetQueuedAudioSize(dev: u32) -> u32;
    fn SDL_CloseAudioDevice(dev: u32);
}

pub struct Platform {
    win: *mut c_void,
    ren: *mut c_void,
    tex: *mut c_void,
    pads: [*mut c_void; 2],
    audio: u32,
    frame: u32,
}
impl Platform {
    pub fn new(size: (i32, i32), full: bool) -> Option<Self> {
        unsafe {
            if SDL_Init(0x0000_6020) < 0 {
                return None;
            }
            let win = SDL_CreateWindow(
                c"KAIROX MANIA".as_ptr(),
                0x2fff0000,
                0x2fff0000,
                size.0,
                size.1,
                0x24,
            );
            if win.is_null() {
                SDL_Quit();
                return None;
            }
            let mut ren = SDL_CreateRenderer(win, -1, 2);
            if ren.is_null() {
                ren = SDL_CreateRenderer(win, -1, 1);
            }
            if ren.is_null() {
                SDL_DestroyWindow(win);
                SDL_Quit();
                return None;
            }
            let tex = SDL_CreateTexture(ren, 0x16362004, 1, W as i32, H as i32);
            if tex.is_null() {
                SDL_DestroyRenderer(ren);
                SDL_DestroyWindow(win);
                SDL_Quit();
                return None;
            }
            let spec = AudioSpec {
                freq: RATE,
                format: 0x8010,
                channels: 1,
                silence: 0,
                samples: 1024,
                padding: 0,
                size: 0,
                callback: 0,
                userdata: 0,
            };
            let audio = if SDL_InitSubSystem(0x10) == 0 {
                SDL_OpenAudioDevice(std::ptr::null(), 0, &spec, null_mut(), 0)
            } else {
                0
            };
            if audio != 0 {
                SDL_PauseAudioDevice(audio, 0);
            }
            let mut p = Self {
                win,
                ren,
                tex,
                pads: [null_mut(); 2],
                audio,
                frame: 0,
            };
            p.display(size, full);
            Some(p)
        }
    }
    pub fn display(&mut self, size: (i32, i32), full: bool) {
        unsafe {
            SDL_SetWindowFullscreen(self.win, if full { 0x1001 } else { 0 });
            if !full {
                SDL_SetWindowSize(self.win, size.0, size.1);
                SDL_SetWindowPosition(self.win, 0x2fff0000, 0x2fff0000);
            }
        }
    }
    pub fn poll(&mut self) -> Option<Raw> {
        unsafe {
            let mut e = [0u64; 8];
            let mut space_pressed = false;
            while SDL_PollEvent(e.as_mut_ptr().cast()) != 0 {
                match e[0] as u32 {
                    0x100 => return None,
                    // SDL_KeyboardEvent stores the scancode at byte offset 16.
                    0x300 if e[2] as u32 == 44 => space_pressed = true,
                    _ => {}
                }
            }
            self.frame = self.frame.wrapping_add(1);
            if self.frame % 60 == 1 {
                for pad in &mut self.pads {
                    if !pad.is_null() && SDL_GameControllerGetAttached(*pad) == 0 {
                        SDL_GameControllerClose(*pad);
                        *pad = null_mut();
                    }
                }
                for i in 0..SDL_NumJoysticks() {
                    let Some(slot) = self.pads.iter().position(|pad| pad.is_null()) else {
                        break;
                    };
                    let id = SDL_JoystickGetDeviceInstanceID(i);
                    if SDL_IsGameController(i) != 0
                        && !self.pads.iter().any(|&pad| {
                            !pad.is_null()
                                && SDL_JoystickInstanceID(SDL_GameControllerGetJoystick(pad)) == id
                        })
                    {
                        self.pads[slot] = SDL_GameControllerOpen(i);
                    }
                }
            }
            let mut raw = Raw {
                focus: SDL_GetWindowFlags(self.win) & 0x200 != 0,
                ..Raw::default()
            };
            let keys = SDL_GetKeyboardState(null_mut());
            let focus = raw.focus;
            let key = |scan: usize| *keys.add(scan) != 0 && focus;
            let mut map = Vec::from([
                (40, 13),
                (41, 27),
                (42, 8),
                (43, 9),
                (44, 32),
                (45, 189),
                (46, 187),
                (47, 219),
                (48, 221),
                (51, 186),
                (55, 190),
                (56, 191),
                (76, 46),
                (79, 39),
                (80, 37),
                (81, 40),
                (82, 38),
                (225, 16),
                (229, 16),
                (224, 17),
                (228, 17),
            ]);
            map.extend((0..26).map(|i| (4 + i, 65 + i as u8)));
            map.extend((0..9).map(|i| (30 + i, 49 + i as u8)));
            map.push((39, 48));
            map.extend((0..12).map(|i| (58 + i, 112 + i as u8)));
            for (a, b) in map {
                if key(a) {
                    raw.set(b, true);
                }
            }
            if space_pressed && raw.focus {
                raw.set(32, true);
            }
            raw.accept = key(40);
            raw.cancel = key(41);
            raw.full = key(68) || (key(40) && (key(226) || key(230)));
            for (i, &controller) in self.pads.iter().enumerate() {
                if controller.is_null() || !raw.focus {
                    continue;
                }
                let actions = if i == 0 {
                    &mut raw.pad
                } else {
                    &mut raw.second_pad
                };
                let b = |i| SDL_GameControllerGetButton(controller, i) != 0;
                let x = SDL_GameControllerGetAxis(controller, 0);
                let y = SDL_GameControllerGetAxis(controller, 1);
                actions[LEFT] = b(13) || x < -13000;
                actions[RIGHT] = b(14) || x > 13000;
                actions[UP] = b(11) || y < -13000;
                actions[DOWN] = b(12) || y > 13000;
                actions[JUMP] = b(0);
                actions[POWER] = b(2);
                actions[WHEEL] = b(3);
                actions[PAUSE] = b(6);
                actions[ROLL] = b(1);
                actions[NEXT] = b(10);
                actions[PREV] = b(9);
                actions[SKILL] = SDL_GameControllerGetAxis(controller, 5) > 12500;
                actions[FORM] = SDL_GameControllerGetAxis(controller, 4) > 12500;
                if i == 0 {
                    raw.accept |= b(0);
                    raw.cancel |= b(4);
                }
            }
            let (mut x, mut y, mut w, mut h) = (0, 0, 0, 0);
            raw.click = SDL_GetMouseState(&mut x, &mut y) & 1 != 0 && raw.focus;
            SDL_GetWindowSize(self.win, &mut w, &mut h);
            raw.mouse = mouse_pos(x, y, w, h);
            Some(raw)
        }
    }
    pub fn present(&mut self, frame: &[u32]) {
        unsafe {
            let (mut w, mut h) = (0, 0);
            SDL_GetWindowSize(self.win, &mut w, &mut h);
            let (x, y, w, h) = viewport(w, h);
            SDL_UpdateTexture(
                self.tex,
                std::ptr::null(),
                frame.as_ptr().cast(),
                W as i32 * 4,
            );
            SDL_RenderClear(self.ren);
            SDL_RenderCopy(self.ren, self.tex, std::ptr::null(), &Rect { x, y, w, h });
            SDL_RenderPresent(self.ren);
        }
    }
    pub fn sound(&mut self, synth: &mut Audio) {
        unsafe {
            if self.audio != 0 && SDL_GetQueuedAudioSize(self.audio) < 2304 {
                let mut buf = [0i16; 1024];
                synth.render(&mut buf);
                SDL_QueueAudio(self.audio, buf.as_ptr().cast(), 2048);
            }
        }
    }
}
impl Drop for Platform {
    fn drop(&mut self) {
        unsafe {
            if self.audio != 0 {
                SDL_CloseAudioDevice(self.audio);
            }
            for &pad in &self.pads {
                if !pad.is_null() {
                    SDL_GameControllerClose(pad);
                }
            }
            SDL_DestroyTexture(self.tex);
            SDL_DestroyRenderer(self.ren);
            SDL_DestroyWindow(self.win);
            SDL_Quit();
        }
    }
}
