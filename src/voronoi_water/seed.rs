// src/voronoi_water/seed.rs

use super::VIRTUAL_W;

#[derive(Clone, Copy)]
pub(super) struct Seed {
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) vx: i32,
    pub(super) vy: i32,
}

impl Seed {
    pub(super) fn random(rng: &mut u32, virtual_height: i32) -> Self {
        *rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = (*rng % VIRTUAL_W as u32) as i32;
        *rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let y = (*rng % virtual_height.max(1) as u32) as i32;
        Self::at(x, y, rng)
    }

    pub(super) fn at(x: i32, y: i32, rng: &mut u32) -> Self {
        *rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut vx = ((*rng >> 8) % 5) as i32 - 2;
        let mut vy = ((*rng >> 16) % 5) as i32 - 2;
        if vx == 0 {
            vx = 1;
        }
        if vy == 0 {
            vy = -1;
        }
        Self { x, y, vx, vy }
    }
}
