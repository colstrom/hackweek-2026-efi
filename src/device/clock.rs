// src/device/clock.rs

use uefi::runtime;

pub(crate) struct FrameClock {
    last_second: u8,
    frames_in_second: u32,
    fps: Option<u32>,
}

impl FrameClock {
    pub(crate) fn init() -> Self {
        let last_second = runtime::get_time().map(|t| t.second()).unwrap_or(0);
        Self {
            last_second,
            frames_in_second: 0,
            fps: None,
        }
    }

    /// Record a completed frame and update the measured FPS whenever the RTC second rolls over.
    pub(crate) fn tick(&mut self) {
        self.frames_in_second += 1;
        let Ok(now) = runtime::get_time() else {
            return;
        };
        let sec = now.second();
        if sec != self.last_second {
            self.last_second = sec;
            self.fps = Some(self.frames_in_second);
            self.frames_in_second = 0;
        }
    }

    pub(crate) fn fps(&self) -> Option<u32> {
        self.fps
    }
}
