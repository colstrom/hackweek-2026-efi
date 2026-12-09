// src/input/lights.rs

/// State machine for the ambient light switch and rapid-flip rave Easter egg.
#[derive(Debug)]
pub struct LightSwitch {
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
    pub const fn is_on(&self) -> bool {
        self.on
    }

    pub const fn is_rave(&self) -> bool {
        self.rave
    }

    /// Flip the light switch, triggering rave mode after 6 rapid toggles.
    pub const fn toggle(&mut self) -> bool {
        if self.rave {
            self.reset();
            return false;
        }
        self.flips = self.flips.saturating_add(1);
        self.frames_since_flip = 0;
        if self.flips >= 6 {
            self.rave = true;
            true
        } else {
            self.on = !self.on;
            false
        }
    }

    /// Directly toggle rave mode on or off.
    pub const fn toggle_rave(&mut self) {
        self.rave = !self.rave;
        self.flips = 0;
        if !self.rave {
            self.on = true;
        }
    }

    /// Restore normal lighting and clear rave state.
    pub const fn reset(&mut self) {
        self.on = true;
        self.rave = false;
        self.flips = 0;
        self.frames_since_flip = 0;
    }

    /// Advance the rapid-flip cooldown counter by one frame.
    pub const fn tick(&mut self) {
        self.frames_since_flip = self.frames_since_flip.saturating_add(1);
        if self.frames_since_flip > 45 {
            self.flips = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rapid_flips_trigger_rave() {
        let mut lights = LightSwitch::default();
        assert!(lights.is_on());
        assert!(!lights.is_rave());

        for _ in 0..5 {
            assert!(!lights.toggle());
        }
        assert!(lights.toggle());
        assert!(lights.is_rave());
    }

    #[test]
    fn cooldown_resets_flip_counter() {
        let mut lights = LightSwitch::default();
        for _ in 0..5 {
            lights.toggle();
        }
        for _ in 0..46 {
            lights.tick();
        }
        assert!(!lights.toggle());
        assert!(!lights.is_rave());
    }
}
