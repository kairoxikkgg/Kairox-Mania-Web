use super::*;
use crate::{audio::RATE, input::*};
use std::{
    ffi::c_void,
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
};

type Handle = *mut c_void;
#[repr(C)]
#[derive(Default)]
struct Point {
    x: i32,
    y: i32,
}
#[repr(C)]
#[derive(Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}
#[repr(C)]
struct Monitor {
    size: u32,
    area: Rect,
    work: Rect,
    flags: u32,
}
#[repr(C)]
struct Msg {
    win: Handle,
    msg: u32,
    w: usize,
    l: isize,
    time: u32,
    p: Point,
    private: u32,
}
#[repr(C)]
struct Class {
    style: u32,
    proc_: unsafe extern "system" fn(Handle, u32, usize, isize) -> isize,
    extra: i32,
    winextra: i32,
    instance: Handle,
    icon: Handle,
    cursor: Handle,
    brush: Handle,
    menu: *const u16,
    name: *const u16,
}
#[repr(C)]
struct Bitmap {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bits: u16,
    compression: u32,
    data: u32,
    x: i32,
    y: i32,
    used: u32,
    important: u32,
    color: u32,
}
#[repr(C)]
struct Gamepad {
    id: u32,
    buttons: u16,
    lt: u8,
    rt: u8,
    x: i16,
    y: i16,
    rx: i16,
    ry: i16,
}
#[repr(C)]
struct Format {
    tag: u16,
    channels: u16,
    rate: u32,
    bytes: u32,
    align: u16,
    bits: u16,
    extra: u16,
}
#[repr(C)]
struct Header {
    data: *mut i16,
    bytes: u32,
    recorded: u32,
    user: usize,
    flags: u32,
    loops: u32,
    next: Handle,
    res: usize,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Handle;
}
#[link(name = "user32")]
unsafe extern "system" {
    fn SetProcessDPIAware() -> i32;
    fn RegisterClassW(class: *const Class) -> u16;
    fn CreateWindowExW(
        ex: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: Handle,
        menu: Handle,
        app: Handle,
        extra: Handle,
    ) -> Handle;
    fn DefWindowProcW(win: Handle, msg: u32, w: usize, l: isize) -> isize;
    fn DestroyWindow(win: Handle) -> i32;
    fn PostQuitMessage(code: i32);
    fn ShowWindow(win: Handle, cmd: i32) -> i32;
    fn LoadCursorW(app: Handle, name: *const u16) -> Handle;
    fn LoadIconW(app: Handle, name: *const u16) -> Handle;
    fn PeekMessageW(msg: *mut Msg, win: Handle, min: u32, max: u32, remove: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn GetForegroundWindow() -> Handle;
    fn GetAsyncKeyState(key: i32) -> i16;
    fn GetCursorPos(p: *mut Point) -> i32;
    fn ScreenToClient(win: Handle, p: *mut Point) -> i32;
    fn GetClientRect(win: Handle, r: *mut Rect) -> i32;
    fn GetDC(win: Handle) -> Handle;
    fn ReleaseDC(win: Handle, dc: Handle) -> i32;
    fn MonitorFromWindow(win: Handle, flags: u32) -> Handle;
    fn GetMonitorInfoW(mon: Handle, info: *mut Monitor) -> i32;
    fn AdjustWindowRectEx(r: *mut Rect, style: u32, menu: i32, extra: u32) -> i32;
    fn SetWindowLongPtrW(win: Handle, index: i32, val: isize) -> isize;
    fn SetWindowPos(win: Handle, above: Handle, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
}
#[link(name = "gdi32")]
unsafe extern "system" {
    fn StretchDIBits(
        dc: Handle,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        sx: i32,
        sy: i32,
        sw: i32,
        sh: i32,
        data: *const c_void,
        bi: *const Bitmap,
        usage: u32,
        rop: u32,
    ) -> i32;
    fn PatBlt(dc: Handle, x: i32, y: i32, w: i32, h: i32, rop: u32) -> i32;
    fn SetStretchBltMode(dc: Handle, mode: i32) -> i32;
}
#[link(name = "winmm")]
unsafe extern "system" {
    fn timeBeginPeriod(ms: u32) -> u32;
    fn timeEndPeriod(ms: u32) -> u32;
    fn waveOutOpen(
        dev: *mut Handle,
        id: u32,
        fmt: *const Format,
        cb: usize,
        instance: usize,
        flags: u32,
    ) -> u32;
    fn waveOutPrepareHeader(dev: Handle, head: *mut Header, size: u32) -> u32;
    fn waveOutUnprepareHeader(dev: Handle, head: *mut Header, size: u32) -> u32;
    fn waveOutWrite(dev: Handle, head: *mut Header, size: u32) -> u32;
    fn waveOutReset(dev: Handle) -> u32;
    fn waveOutClose(dev: Handle) -> u32;
}
#[link(name = "xinput")]
unsafe extern "system" {
    fn XInputGetState(index: u32, state: *mut Gamepad) -> u32;
}

const STYLE: u32 = 0x00cf0000;
const FULL_STYLE: u32 = 0x80000000;

unsafe extern "system" fn window_proc(win: Handle, msg: u32, w: usize, l: isize) -> isize {
    unsafe {
        match msg {
            0x02 => {
                PostQuitMessage(0);
                0
            }
            0x14 => 1,
            0x112 if w & 0xfff0 == 0xf100 => 0,
            _ => DefWindowProcW(win, msg, w, l),
        }
    }
}
struct Buffer {
    samples: [i16; 1024],
    head: Header,
}
pub struct Platform {
    win: Handle,
    dc: Handle,
    audio: Handle,
    buffers: Vec<Box<Buffer>>,
    devices: [Option<u32>; 2],
    frames: u32,
}
impl Platform {
    pub fn new(size: (i32, i32), full: bool) -> Option<Self> {
        unsafe {
            SetProcessDPIAware();
            timeBeginPeriod(1);
            let class: Vec<_> = "KairoxNative\0".encode_utf16().collect();
            let title: Vec<_> = "KAIROX MANIA\0".encode_utf16().collect();
            let app = GetModuleHandleW(null());
            let wc = Class {
                style: 0x23,
                proc_: window_proc,
                extra: 0,
                winextra: 0,
                instance: app,
                icon: LoadIconW(app, 1 as *const u16),
                cursor: LoadCursorW(null_mut(), 32512 as *const u16),
                brush: null_mut(),
                menu: null(),
                name: class.as_ptr(),
            };
            if RegisterClassW(&wc) == 0 {
                timeEndPeriod(1);
                return None;
            }
            let win = CreateWindowExW(
                0,
                class.as_ptr(),
                title.as_ptr(),
                STYLE,
                0,
                0,
                size.0,
                size.1,
                null_mut(),
                null_mut(),
                app,
                null_mut(),
            );
            if win.is_null() {
                timeEndPeriod(1);
                return None;
            }
            let dc = GetDC(win);
            SetStretchBltMode(dc, 3);
            let mut audio = null_mut();
            let fmt = Format {
                tag: 1,
                channels: 1,
                rate: RATE as u32,
                bytes: RATE as u32 * 2,
                align: 2,
                bits: 16,
                extra: 0,
            };
            if waveOutOpen(&mut audio, u32::MAX, &fmt, 0, 0, 0) != 0 {
                audio = null_mut();
            }
            let mut buffers = Vec::new();
            if !audio.is_null() {
                for _ in 0..3 {
                    let mut b = Box::new(Buffer {
                        samples: [0; 1024],
                        head: zeroed(),
                    });
                    b.head.data = b.samples.as_mut_ptr();
                    b.head.bytes = 2048;
                    if waveOutPrepareHeader(audio, &mut b.head, size_of::<Header>() as u32) == 0 {
                        buffers.push(b);
                    }
                }
            }
            let mut this = Self {
                win,
                dc,
                audio,
                buffers,
                devices: [None; 2],
                frames: 0,
            };
            this.display(size, full);
            ShowWindow(win, 5);
            Some(this)
        }
    }
    pub fn display(&mut self, size: (i32, i32), full: bool) {
        unsafe {
            let monitor = MonitorFromWindow(self.win, 2);
            let mut info = Monitor {
                size: size_of::<Monitor>() as u32,
                area: Rect::default(),
                work: Rect::default(),
                flags: 0,
            };
            if GetMonitorInfoW(monitor, &mut info) == 0 {
                return;
            }
            let style = if full { FULL_STYLE } else { STYLE };
            SetWindowLongPtrW(self.win, -16, style as isize);
            let (x, y, w, h) = if full {
                (
                    info.area.left,
                    info.area.top,
                    info.area.right - info.area.left,
                    info.area.bottom - info.area.top,
                )
            } else {
                let mut rect = Rect {
                    left: 0,
                    top: 0,
                    right: size.0,
                    bottom: size.1,
                };
                AdjustWindowRectEx(&mut rect, style, 0, 0);
                let area_w = info.work.right - info.work.left;
                let area_h = info.work.bottom - info.work.top;
                let w = (rect.right - rect.left).min(area_w);
                let h = (rect.bottom - rect.top).min(area_h);
                (
                    info.work.left + (area_w - w) / 2,
                    info.work.top + (area_h - h) / 2,
                    w,
                    h,
                )
            };
            SetWindowPos(self.win, null_mut(), x, y, w, h, 0x0020 | 0x0010 | 0x0004);
        }
    }
    pub fn poll(&mut self) -> Option<Raw> {
        unsafe {
            let mut msg: Msg = zeroed();
            let mut space_pressed = false;
            while PeekMessageW(&mut msg, null_mut(), 0, 0, 1) != 0 {
                if msg.msg == 0x12 {
                    return None;
                }
                space_pressed |= msg.msg == 0x100 && msg.w == 32;
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let active = GetForegroundWindow() == self.win;
            let mut raw = Raw {
                focus: active,
                ..Raw::default()
            };
            if !active {
                return Some(raw);
            }
            let key = |k| GetAsyncKeyState(k) < 0;
            for k in 8..=254 {
                if key(k) {
                    raw.set(k as u8, true);
                }
            }
            if space_pressed {
                raw.set(32, true);
            }
            raw.accept = key(13);
            raw.cancel = key(27);
            raw.full = key(122) || (key(18) && key(13));
            raw.click = key(1);
            let mut point = Point::default();
            let mut rect = Rect::default();
            GetCursorPos(&mut point);
            ScreenToClient(self.win, &mut point);
            GetClientRect(self.win, &mut rect);
            raw.mouse = mouse_pos(point.x, point.y, rect.right, rect.bottom);
            self.frames = self.frames.wrapping_add(1);
            let mut g: Gamepad = zeroed();
            if self.frames % 60 == 1 {
                for id in 0..4 {
                    let Some(slot) = self.devices.iter().position(Option::is_none) else {
                        break;
                    };
                    if !self.devices.contains(&Some(id)) && XInputGetState(id, &mut g) == 0 {
                        self.devices[slot] = Some(id);
                    }
                }
            }
            for (i, device) in self.devices.iter_mut().enumerate() {
                let Some(id) = *device else { continue };
                if XInputGetState(id, &mut g) != 0 {
                    *device = None;
                    continue;
                }
                let actions = if i == 0 {
                    &mut raw.pad
                } else {
                    &mut raw.second_pad
                };
                let b = |n| g.buttons & n != 0;
                actions[LEFT] = b(4) || g.x < -13000;
                actions[RIGHT] = b(8) || g.x > 13000;
                actions[UP] = b(1) || g.y > 13000;
                actions[DOWN] = b(2) || g.y < -13000;
                actions[JUMP] = b(0x1000);
                actions[POWER] = b(0x4000);
                actions[WHEEL] = b(0x8000);
                actions[PAUSE] = b(0x0010);
                actions[ROLL] = b(0x2000);
                actions[NEXT] = b(0x0200);
                actions[PREV] = b(0x0100);
                actions[SKILL] = g.rt > 97;
                actions[FORM] = g.lt > 97;
                if i == 0 {
                    raw.accept |= b(0x1000);
                    raw.cancel |= b(0x0020);
                }
            }
            Some(raw)
        }
    }
    pub fn present(&mut self, frame: &[u32]) {
        unsafe {
            let mut rect = Rect::default();
            if GetClientRect(self.win, &mut rect) == 0 || rect.right < 2 || rect.bottom < 2 {
                return;
            }
            let (x, y, w, h) = viewport(rect.right, rect.bottom);
            if x > 0 {
                PatBlt(self.dc, 0, 0, x, rect.bottom, 0x42);
                PatBlt(self.dc, x + w, 0, rect.right - x - w, rect.bottom, 0x42);
            }
            if y > 0 {
                PatBlt(self.dc, 0, 0, rect.right, y, 0x42);
                PatBlt(self.dc, 0, y + h, rect.right, rect.bottom - y - h, 0x42);
            }
            let info = Bitmap {
                size: 40,
                width: W as i32,
                height: -(H as i32),
                planes: 1,
                bits: 32,
                compression: 0,
                data: 0,
                x: 0,
                y: 0,
                used: 0,
                important: 0,
                color: 0,
            };
            StretchDIBits(
                self.dc,
                x,
                y,
                w,
                h,
                0,
                0,
                W as i32,
                H as i32,
                frame.as_ptr().cast(),
                &info,
                0,
                0x00cc0020,
            );
        }
    }
    pub fn sound(&mut self, synth: &mut Audio) {
        unsafe {
            let queued = self
                .buffers
                .iter()
                .filter(|b| std::ptr::addr_of!(b.head.flags).read_volatile() & 0x10 != 0)
                .count();
            if queued >= 2 {
                return;
            }
            if let Some(b) = self
                .buffers
                .iter_mut()
                .find(|b| std::ptr::addr_of!(b.head.flags).read_volatile() & 0x10 == 0)
            {
                synth.render(&mut b.samples);
                waveOutWrite(self.audio, &mut b.head, size_of::<Header>() as u32);
            }
        }
    }
}
impl Drop for Platform {
    fn drop(&mut self) {
        unsafe {
            if !self.audio.is_null() {
                waveOutReset(self.audio);
                for b in &mut self.buffers {
                    waveOutUnprepareHeader(self.audio, &mut b.head, size_of::<Header>() as u32);
                }
                waveOutClose(self.audio);
            }
            ReleaseDC(self.win, self.dc);
            DestroyWindow(self.win);
            timeEndPeriod(1);
        }
    }
}
