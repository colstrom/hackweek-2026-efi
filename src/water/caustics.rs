// src/water/caustics.rs

use bounded_integer::BoundedI32;

use super::ShaderMode;
use super::WaterSim;
use super::web;
use crate::geom::Rect;
use crate::geom::VIRTUAL_W;
use crate::geom::VirtualDelta;
use crate::geom::VirtualPos;
use crate::gfx::Canvas;
use crate::gfx::Pixel;

/// Procedural wave height (`0..=63`) sampled at a virtual water coordinate.
pub type WaveHeight = BoundedI32<0, 63>;

/// Neutral wave height (`32`) used when the boat cursor is inactive.
pub const MID_WAVE_HEIGHT: WaveHeight = WaveHeight::const_new::<32>();

const WAVE_HEIGHT_MASK: i32 = 0x3F;
const VORONOI_DISP_SHIFT: u32 = 2;
const CAUSTIC_EDGE_MAX_DIST_SQ: i32 = 4096;
const CAUSTIC_EDGE_SHIFT: u32 = 5;
const CAUSTIC_EDGE_WIDTH: i32 = 18;
const CAUSTIC_FOAM_GAIN: i32 = 10;

struct VoronoiHit {
    d1: i32,
    d2: i32,
    nearest_offset: VirtualDelta,
}

impl WaterSim {
    #[expect(clippy::arithmetic_side_effects, reason = "virtual coordinates are bounded within 0..=800")]
    fn nearest_voronoi_cells(&self, p: VirtualPos) -> VoronoiHit {
        let mut d1 = i32::MAX;
        let mut d2 = i32::MAX;
        let mut nearest_offset = VirtualDelta::default();

        for s in self.seeds.as_slice().iter().chain(self.grabbed.iter()) {
            let dx = p.x - s.pos.x;
            let dy = p.y - s.pos.y;
            let dist_sq = dx * dx + dy * dy;

            if dist_sq < d1 {
                d2 = d1;
                d1 = dist_sq;
                nearest_offset = VirtualDelta::new(dx, dy);
            } else if dist_sq < d2 && (dx != nearest_offset.dx || dy != nearest_offset.dy) {
                d2 = dist_sq;
            }
        }

        VoronoiHit { d1, d2, nearest_offset }
    }

    /// Sample the local wave height (`0..=63`) at `pos`.
    #[expect(clippy::arithmetic_side_effects, reason = "masked to 0..=63 via WAVE_HEIGHT_MASK")]
    pub fn wave_height_at(&self, pos: VirtualPos) -> WaveHeight {
        let hit = self.nearest_voronoi_cells(pos);
        let ripple = self.ripples.sample(pos);
        let disp_x = pos.x + (hit.nearest_offset.dx >> VORONOI_DISP_SHIFT) + ripple.warp.dx;
        let disp_y = pos.y + (hit.nearest_offset.dy >> VORONOI_DISP_SHIFT) + ripple.warp.dy;
        let raw = ((disp_x.wrapping_add(self.tick)) ^ (disp_y.wrapping_sub(self.tick))) & WAVE_HEIGHT_MASK;
        WaveHeight::new_saturating(raw)
    }

    const fn apply_lighting(&self, mut pixel: Pixel) -> Pixel {
        if !self.lights_on {
            pixel.red >>= 2;
            pixel.green >>= 2;
            pixel.blue >>= 2;
        }
        pixel
    }

    #[expect(clippy::arithmetic_side_effects, reason = "bounded virtual coordinates and clamped edge distance")]
    fn sample_caustics(&self, p: VirtualPos) -> Pixel {
        let hit = self.nearest_voronoi_cells(p);
        let ripple = self.ripples.sample(p);

        let disp_x = p.x + (hit.nearest_offset.dx >> VORONOI_DISP_SHIFT) + ripple.warp.dx;
        let disp_y = p.y + (hit.nearest_offset.dy >> VORONOI_DISP_SHIFT) + ripple.warp.dy;
        let wave = ((disp_x.wrapping_add(self.tick)) ^ (disp_y.wrapping_sub(self.tick))) & WAVE_HEIGHT_MASK;

        let edge = (hit.d2.saturating_sub(hit.d1)).clamp(0, CAUSTIC_EDGE_MAX_DIST_SQ) >> CAUSTIC_EDGE_SHIFT;
        let ridge_foam = if edge < CAUSTIC_EDGE_WIDTH {
            (CAUSTIC_EDGE_WIDTH - edge) * CAUSTIC_FOAM_GAIN
        } else {
            0
        };

        self.apply_lighting(self.palette.shade(wave, ridge_foam + ripple.foam))
    }

    /// Render the active water shader into `canvas`.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::arithmetic_side_effects,
        reason = "16.16 fixed-point projection over bounded screen dimensions"
    )]
    pub fn render(&self, canvas: &mut Canvas<'_>) {
        let width = canvas.width();
        let height = canvas.height();
        let scale_fp = (i64::from(VIRTUAL_W) << 16) / width as i64;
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
                        let ripple = self.ripples.sample(vpos);
                        let raw = web::sample_web((x / step) as i32, (y / step) as i32, self.tick, ripple, self.palette);
                        self.apply_lighting(raw)
                    }
                };
                canvas.fill_rect(Rect::new(x, y, step, step), pixel);
            }
        }
    }
}
