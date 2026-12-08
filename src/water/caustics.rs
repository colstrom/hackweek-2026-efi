// src/water/caustics.rs

use super::ShaderMode;
use super::WaterSim;
use super::web;
use crate::geom::Rect;
use crate::geom::VIRTUAL_WIDTH;
use crate::geom::VirtualPos;
use crate::gfx::Canvas;
use crate::gfx::Pixel;

const VIRTUAL_W: i32 = VIRTUAL_WIDTH as i32;

impl WaterSim {
    /// Sample the local wave height (`0..=63`) at `pos`.
    pub fn wave_height_at(&self, pos: VirtualPos) -> i32 {
        let mut d1 = i32::MAX;
        let mut nearest_dx = 0;
        let mut nearest_dy = 0;
        for s in self.seeds.as_slice().iter() {
            let dx = pos.x - s.pos.x;
            let dy = pos.y - s.pos.y;
            let dist_sq = dx * dx + dy * dy;
            if dist_sq < d1 {
                d1 = dist_sq;
                nearest_dx = dx;
                nearest_dy = dy;
            }
        }
        let (rw_x, rw_y, _) = self.ripples.sample(pos);
        let disp_x = pos.x + (nearest_dx >> 2) + rw_x;
        let disp_y = pos.y + (nearest_dy >> 2) + rw_y;
        ((disp_x + self.tick) ^ (disp_y - self.tick)) & 0x3F
    }

    const fn apply_lighting(&self, mut pixel: Pixel) -> Pixel {
        if !self.lights_on {
            pixel.red >>= 2;
            pixel.green >>= 2;
            pixel.blue >>= 2;
        }
        pixel
    }

    fn sample_caustics(&self, p: VirtualPos) -> Pixel {
        let mut d1 = i32::MAX;
        let mut d2 = i32::MAX;
        let mut nearest_dx = 0;
        let mut nearest_dy = 0;

        for s in self.seeds.as_slice().iter() {
            let dx = p.x - s.pos.x;
            let dy = p.y - s.pos.y;
            let dist_sq = dx * dx + dy * dy;

            if dist_sq < d1 {
                d2 = d1;
                d1 = dist_sq;
                nearest_dx = dx;
                nearest_dy = dy;
            } else if dist_sq < d2 && (dx != nearest_dx || dy != nearest_dy) {
                d2 = dist_sq;
            }
        }

        let (rw_x, rw_y, r_foam) = self.ripples.sample(p);
        let disp_x = p.x + (nearest_dx >> 2) + rw_x;
        let disp_y = p.y + (nearest_dy >> 2) + rw_y;
        let wave = ((disp_x + self.tick) ^ (disp_y - self.tick)) & 0x3F;
        let edge = (d2 - d1).clamp(0, 4096) >> 5;
        let foam = (if edge < 18 { (18 - edge) * 10 } else { 0 }) + r_foam;
        self.apply_lighting(self.palette.shade(wave, foam))
    }

    /// Render the active water shader into `canvas`.
    pub fn render(&self, canvas: &mut Canvas<'_>) {
        let width = canvas.width();
        let height = canvas.height();
        let scale_fp = ((VIRTUAL_W as i64) << 16) / width.max(1) as i64;
        let step = match self.mode {
            ShaderMode::Caustics => self.step,
            ShaderMode::PixelWeb => (width / 1280).clamp(1, 2),
        };

        for y in (0..height).step_by(step) {
            let py = ((y as i64 * scale_fp) >> 16) as i32;

            for x in (0..width).step_by(step) {
                let px = ((x as i64 * scale_fp) >> 16) as i32;
                let vpos = VirtualPos::new(px, py);
                let pixel = match self.mode {
                    ShaderMode::Caustics => self.sample_caustics(vpos),
                    ShaderMode::PixelWeb => {
                        let (rw_x, rw_y, r_foam) = self.ripples.sample(vpos);
                        let raw = web::sample_web((x / step) as i32, (y / step) as i32, self.tick, rw_x, rw_y, r_foam, self.palette);
                        self.apply_lighting(raw)
                    }
                };
                canvas.fill_rect(Rect::new(x, y, step, step), pixel);
            }
        }
    }
}
