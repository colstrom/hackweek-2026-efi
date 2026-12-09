// src/water/web.rs

use super::Palette;
use super::ripple::WaveSample;
use super::seed::Rng;
use crate::gfx::Pixel;

const TILE: usize = 128;
const TILE_MASK: i32 = 127;
const HALF_TILE: i32 = 64;
const WEB_DOTS: usize = 14;
const WEB_EDGE_WIDTH: i32 = 12;

/// 32-entry fixed-point sine table (`-4..=4`) for subtle underwater UV wobble.
const WOBBLE_LUT: [i32; 32] = [
    0, 1, 2, 2, 3, 3, 4, 4, 4, 4, 4, 3, 3, 2, 2, 1, 0, -1, -2, -2, -3, -3, -4, -4, -4, -4, -4, -3, -3, -2, -2, -1,
];

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "compile-time 128x128 lookup table with bounded indices"
)]
const fn bake_toroidal_web(seed: u32) -> [u8; TILE * TILE] {
    let mut rng = Rng::new(seed);
    let mut dots = [(0i32, 0i32); WEB_DOTS];
    let mut i = 0;
    while i < WEB_DOTS {
        let x = (rng.next_u32() % TILE as u32) as i32;
        let y = (rng.next_u32() % TILE as u32) as i32;
        dots[i] = (x, y);
        i += 1;
    }

    let mut mask = [0u8; TILE * TILE];
    let mut y = 0i32;
    while y < TILE as i32 {
        let mut x = 0i32;
        while x < TILE as i32 {
            let mut d1 = i32::MAX;
            let mut d2 = i32::MAX;
            let mut s = 0;
            while s < WEB_DOTS {
                let (sx, sy) = dots[s];
                let mut dx = (x - sx).abs();
                let mut dy = (y - sy).abs();
                if dx > HALF_TILE {
                    dx = TILE as i32 - dx;
                }
                if dy > HALF_TILE {
                    dy = TILE as i32 - dy;
                }
                let dist_sq = dx * dx + dy * dy;
                if dist_sq < d1 {
                    d2 = d1;
                    d1 = dist_sq;
                } else if dist_sq < d2 && dist_sq != d1 {
                    d2 = dist_sq;
                }
                s += 1;
            }
            let diff = d2 - d1;
            let clamped = if diff < 0 {
                0
            } else if diff > 512 {
                512
            } else {
                diff
            };
            let edge = clamped >> 5;
            mask[(y as usize) * TILE + (x as usize)] = if edge < WEB_EDGE_WIDTH { (WEB_EDGE_WIDTH - edge) as u8 } else { 0 };
            x += 1;
        }
        y += 1;
    }
    mask
}

static WEB_A: [u8; TILE * TILE] = bake_toroidal_web(0x1337_CAFE);
static WEB_B: [u8; TILE * TILE] = bake_toroidal_web(0xCAFE_1337);

/// Sample quantized pixel-art water caustics at native screen pixel `(x, y)` with UV ripple offsets.
#[inline]
#[expect(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "indices are bitwise-masked to 0..31 and 0..127 within fixed arrays"
)]
pub(super) fn sample_web(x: i32, y: i32, tick: i32, ripple: WaveSample, palette: Palette) -> Pixel {
    let wob_x = WOBBLE_LUT[((y + tick) >> 2).cast_unsigned() as usize & 31];
    let wob_y = WOBBLE_LUT[((x - tick) >> 2).cast_unsigned() as usize & 31];
    let u = x + wob_x + ripple.warp.dx;
    let v = y + wob_y + ripple.warp.dy;

    let ua = ((u + (tick >> 1)) & TILE_MASK).cast_unsigned() as usize;
    let va = ((v + (tick >> 2)) & TILE_MASK).cast_unsigned() as usize;
    let ub = ((u - (tick >> 2) + 37) & TILE_MASK).cast_unsigned() as usize;
    let vb = ((v + (tick >> 1) + 73) & TILE_MASK).cast_unsigned() as usize;

    let sample_a = i32::from(WEB_A[va * TILE + ua]);
    let sample_b = i32::from(WEB_B[vb * TILE + ub]);
    let cross = sample_a + sample_b + (ripple.foam >> 3);

    // Quantize into 3 crisp pixel-art bands + sparse animated sparkle glints
    let glint = (u.wrapping_mul(31) ^ v.wrapping_mul(17) ^ (tick >> 2)).trailing_zeros() >= 6;
    if cross >= 16 || (cross >= 13 && glint) {
        palette.shade(60, 175)
    } else if cross >= 9 {
        palette.shade(36, 65)
    } else {
        palette.shade(14, 0)
    }
}
