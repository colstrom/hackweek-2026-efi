// src/app/lights.rs

/// State machine for the ambient light switch and rapid-flip rave Easter egg.
pub(super) struct LightSwitch {
    on: bool,
    rave: bool,
    flips: u8,
    frames_since_flip: u8,
}

impl Default for LightSwitch {
    fn default() -> Self {
        Self {
            on: true,
            rave: false,
            flips: 0,
            frames_since_flip: 0,
        }
    }
}

impl LightSwitch {
    pub(super) fn is_on(&self) -> bool {
        self.on
    }

    pub(super) fn is_rave(&self) -> bool {
        self.rave
    }

    /// Flip the light switch, triggering rave mode after 6 rapid toggles.
    pub(super) fn toggle(&mut self) {
        if self.rave {
            self.reset();
            return;
        }
        self.flips = self.flips.saturating_add(1);
        self.frames_since_flip = 0;
        if self.flips >= 6 {
            self.rave = true;
            log::info!("THE SYSTEM IS DOWN!");
        } else {
            self.on = !self.on;
        }
    }

    /// Directly toggle rave mode on or off.
    pub(super) fn toggle_rave(&mut self) {
        self.rave = !self.rave;
        self.flips = 0;
        if !self.rave {
            self.on = true;
        }
    }

    /// Restore normal lighting and clear rave state.
    pub(super) fn reset(&mut self) {
        self.on = true;
        self.rave = false;
        self.flips = 0;
        self.frames_since_flip = 0;
    }

    /// Advance the rapid-flip cooldown counter by one frame.
    pub(super) fn tick(&mut self) {
        self.frames_since_flip = self.frames_since_flip.saturating_add(1);
        if self.frames_since_flip > 45 {
            self.flips = 0;
        }
    }
}
