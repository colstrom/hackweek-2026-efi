// src/device/tablet/pointer_state.rs

use crate::VIRTUAL_WIDTH;

const TABLET_AXIS_MAX: u64 = 32767;

/// Normalized pointer state mapped into both screen pixels and virtual shader coordinates.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct PointerState {
    pub(crate) visible: bool,
    pub(crate) raw_x: u16,
    pub(crate) raw_y: u16,
    /// Screen pixel coordinates (0..width, 0..height)
    pub(crate) px: usize,
    pub(crate) py: usize,
    /// Virtual shader coordinates (0..800, 0..virtual_height)
    pub(crate) vx: i32,
    pub(crate) vy: i32,
    /// Virtual coordinate delta since the previous tablet report
    pub(crate) dvx: i32,
    pub(crate) dvy: i32,
    pub(crate) left_down: bool,
    pub(crate) right_down: bool,
    pub(crate) middle_down: bool,
    /// Single-frame rising edges
    pub(crate) left_clicked: bool,
    pub(crate) right_clicked: bool,
    pub(crate) middle_clicked: bool,
    pub(crate) wheel_delta: i32,
}

impl PointerState {
    /// Recompute screen pixel `(px, py)` and virtual shader `(vx, vy)` coordinates from raw tablet axes.
    pub(crate) fn rescale(&mut self, width: usize, height: usize) {
        if !self.visible || width == 0 || height == 0 {
            return;
        }
        let prev_vx = self.vx;
        let prev_vy = self.vy;

        let rx = (self.raw_x as u64).min(TABLET_AXIS_MAX);
        let ry = (self.raw_y as u64).min(TABLET_AXIS_MAX);

        self.px = ((rx * (width as u64 - 1)) / TABLET_AXIS_MAX) as usize;
        self.py = ((ry * (height as u64 - 1)) / TABLET_AXIS_MAX) as usize;

        let virtual_width = VIRTUAL_WIDTH as u64;
        let virtual_height = ((height as u64) * virtual_width) / (width as u64).max(1);
        self.vx = ((rx * virtual_width) / TABLET_AXIS_MAX) as i32;
        self.vy = ((ry * virtual_height) / TABLET_AXIS_MAX) as i32;
        self.dvx = self.vx - prev_vx;
        self.dvy = self.vy - prev_vy;
    }
}
