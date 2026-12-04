use crate::{
    audio::Audio,
    render::{H, W},
};
use std::time::{Duration, Instant};

pub fn viewport(w: i32, h: i32) -> (i32, i32, i32, i32) {
    let ww = w.min(h * W as i32 / H as i32).max(1);
    let hh = h.min(w * H as i32 / W as i32).max(1);
    ((w - ww) / 2, (h - hh) / 2, ww, hh)
}
pub fn mouse_pos(x: i32, y: i32, w: i32, h: i32) -> (i32, i32) {
    let (ox, oy, w, h) = viewport(w, h);
    if x < ox || y < oy || x >= ox + w || y >= oy + h {
        return (-1, -1);
    }
    ((x - ox) * W as i32 / w, (y - oy) * H as i32 / h)
}

pub struct FrameClock {
    next: Instant,
}
impl FrameClock {
    pub fn new() -> Self {
        Self {
            next: Instant::now(),
        }
    }
    pub fn wait(&mut self) {
        self.next += Duration::from_nanos(16_666_667);
        let now = Instant::now();
        if self.next + Duration::from_millis(40) < now {
            self.next = now;
        }
        while let Some(left) = self.next.checked_duration_since(Instant::now()) {
            if left > Duration::from_millis(2) {
                std::thread::sleep(left - Duration::from_millis(1));
            } else {
                std::thread::yield_now();
            }
        }
    }
}

#[cfg(windows)]
#[path = "win.rs"]
mod native;
#[cfg(not(windows))]
#[path = "sdl.rs"]
mod native;
pub use native::Platform;
