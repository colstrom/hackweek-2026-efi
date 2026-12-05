// src/voronoi_water/web.rs

use alloc::boxed::Box;
use alloc::vec;

use uefi::proto::console::gop::BltPixel;

use super::Palette;

const TILE: usize = 128;
const TILE_MASK: i32 = 127;
const WEB_DOTS: usize = 14;

/// 32-entry fixed-point sine table (`-4..=4`) for subtle underwater UV wobble.
const WOBBLE_LUT: [i32; 32] = [
    0, 1, 2, 2, 3, 3, 4, 4, 4, 4, 4, 3, 3, 2, 2, 1, 0, -1, -2, -2, -3, -3, -4, -4, -4, -4, -4, -3, -3, -2, -2, -1,
];

fn next_rand(rng: &mut u32) -> u32 {
    *rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
    *rng
}

fn bake_toroidal_web(rng: &mut u32) -> Box<[u8]> {
    let mut dots = [(0i32, 0i32); WEB_DOTS];
    for dot in dots.iter_mut() {
        let x = (next_rand(rng) % TILE as u32) as i32;
        let y = (next_rand(rng) % TILE as u32) as i32;
        *dot = (x, y);
    }

    let mut mask = vec![0u8; TILE * TILE].into_boxed_slice();
    for y in 0..TILE as i32 {
        for x in 0..TILE as i32 {
            let mut d1 = i32::MAX;
            let mut d2 = i32::MAX;
            for &(sx, sy) in dots.iter() {
                let mut dx = (x - sx).abs();
                let mut dy = (y - sy).abs();
                if dx > 64 {
                    dx = 128 - dx;
                }
                if dy > 64 {
                    dy = 128 - dy;
                }
                let dist_sq = dx * dx + dy * dy;
                if dist_sq < d1 {
                    d2 = d1;
                    d1 = dist_sq;
                } else if dist_sq < d2 && dist_sq != d1 {
                    d2 = dist_sq;
                }
            }
            let edge = (d2 - d1).clamp(0, 512) >> 5;
            mask[(y as usize) * TILE + (x as usize)] = if edge < 12 { (12 - edge) as u8 } else { 0 };
        }
    }
    mask
}

/// Dual toroidal 128x128 sliding Voronoi web pixel-art renderer.
pub(super) struct SlidingWeb {
    web_a: Box<[u8]>,
    web_b: Box<[u8]>,
}

impl SlidingWeb {
    /// Bake two tileable 128x128 Voronoi edge masks from `rng`.
    pub(super) fn new(rng: &mut u32) -> Self {
        Self {
            web_a: bake_toroidal_web(rng),
            web_b: bake_toroidal_web(rng),
        }
    }

    /// Sample quantized pixel-art water caustics at native screen pixel `(x, y)` with UV ripple offsets.
    #[inline]
    pub(super) fn sample(&self, x: i32, y: i32, tick: i32, rw_x: i32, rw_y: i32, r_foam: i32, palette: Palette) -> BltPixel {
        let wob_x = WOBBLE_LUT[((y + tick) >> 2) as usize & 31];
        let wob_y = WOBBLE_LUT[((x - tick) >> 2) as usize & 31];
        let u = x + wob_x + rw_x;
        let v = y + wob_y + rw_y;

        let ua = ((u + (tick >> 1)) & TILE_MASK) as usize;
        let va = ((v + (tick >> 2)) & TILE_MASK) as usize;
        let ub = ((u - (tick >> 2) + 37) & TILE_MASK) as usize;
        let vb = ((v + (tick >> 1) + 73) & TILE_MASK) as usize;

        let a = self.web_a[va * TILE + ua] as i32;
        let b = self.web_b[vb * TILE + ub] as i32;
        let cross = a + b + (r_foam >> 3);

        // Quantize into 3 crisp pixel-art bands + sparse animated sparkle glints
        let glint = ((u.wrapping_mul(31) ^ v.wrapping_mul(17) ^ (tick >> 2)) & 0x3F) == 0;
        if cross >= 16 || (cross >= 13 && glint) {
            palette.shade(60, 175)
        } else if cross >= 9 {
            palette.shade(36, 65)
        } else {
            palette.shade(14, 0)
        }
    }
}
