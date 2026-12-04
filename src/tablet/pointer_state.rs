// src/tablet/pointer_state.rs

const TABLET_AXIS_MAX: u64 = 32767;
const VIRTUAL_WIDTH: u64 = 800;

#[derive(Debug, Clone, Copy, Default)]
pub struct PointerState {
    pub visible: bool,
    pub raw_x: u16,
    pub raw_y: u16,
    /// Screen pixel coordinates (0..width, 0..height)
    pub px: usize,
    pub py: usize,
    /// Virtual shader coordinates (0..800, 0..virtual_height)
    pub vx: i32,
    pub vy: i32,
    pub left_down: bool,
    pub right_down: bool,
    pub middle_down: bool,
    /// Single-frame rising edges
    pub left_clicked: bool,
    pub right_clicked: bool,
    pub wheel_delta: i32,
}

impl PointerState {
    pub fn rescale(&mut self, width: usize, height: usize) {
        if !self.visible || width == 0 || height == 0 {
            return;
        }
        let rx = (self.raw_x as u64).min(TABLET_AXIS_MAX);
        let ry = (self.raw_y as u64).min(TABLET_AXIS_MAX);

        self.px = ((rx * (width as u64 - 1)) / TABLET_AXIS_MAX) as usize;
        self.py = ((ry * (height as u64 - 1)) / TABLET_AXIS_MAX) as usize;

        let virtual_height = ((height as u64) * VIRTUAL_WIDTH) / (width as u64).max(1);
        self.vx = ((rx * VIRTUAL_WIDTH) / TABLET_AXIS_MAX) as i32;
        self.vy = ((ry * virtual_height) / TABLET_AXIS_MAX) as i32;
    }
}
