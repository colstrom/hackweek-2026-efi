// src/voronoi_water.rs

mod palette;
mod seed;

use alloc::vec::Vec;

pub(crate) use palette::Palette;
use seed::Seed;
use uefi::proto::console::gop::BltPixel;

use crate::VIRTUAL_WIDTH;

const VIRTUAL_W: i32 = VIRTUAL_WIDTH as i32;
const DEFAULT_SEEDS: usize = 24;
const MIN_SEEDS: usize = 4;
const MAX_SEEDS: usize = 64;

fn fill_block(target: &mut [BltPixel], width: usize, height: usize, x: usize, y: usize, step: usize, pixel: BltPixel) {
    let max_dy = step.min(height - y);
    let max_dx = step.min(width - x);
    for dy in 0..max_dy {
        let row = (y + dy) * width + x;
        target[row..row + max_dx].fill(pixel);
    }
}

pub(crate) struct VoronoiWater {
    width: usize,
    height: usize,
    virtual_height: i32,
    step: usize,
    palette: Palette,
    rng: u32,
    seeds: Vec<Seed>,
}

impl VoronoiWater {
    pub(crate) fn new(width: usize, height: usize) -> Self {
        let virtual_height = ((height as i64 * VIRTUAL_W as i64) / width.max(1) as i64) as i32;
        // Scale block size at high resolutions (2x2 up to ~1080p, 3x3 at 1440p, 4x4 at 4K)
        let step = (width / VIRTUAL_WIDTH).clamp(2, 4);

        let mut rng: u32 = 0x1337_CAFE;
        let seeds = (0..DEFAULT_SEEDS).map(|_| Seed::random(&mut rng, virtual_height)).collect();

        Self {
            width,
            height,
            virtual_height,
            step,
            palette: Palette::default(),
            rng,
            seeds,
        }
    }

    pub(crate) fn seed_count(&self) -> usize {
        self.seeds.len()
    }

    pub(crate) fn adjust_seed_count(&mut self, delta: isize) -> usize {
        let target = (self.seeds.len() as isize + delta).clamp(MIN_SEEDS as isize, MAX_SEEDS as isize) as usize;
        if target < self.seeds.len() {
            self.seeds.truncate(target);
        } else {
            while self.seeds.len() < target {
                self.seeds.push(Seed::random(&mut self.rng, self.virtual_height));
            }
        }
        self.seeds.len()
    }

    /// Spawn a new seed at virtual coordinates `(vx, vy)`, recycling the oldest if at `MAX_SEEDS`.
    pub(crate) fn spawn_seed(&mut self, vx: i32, vy: i32) {
        let x = vx.clamp(1, VIRTUAL_W - 1);
        let y = vy.clamp(1, self.virtual_height.max(2) - 1);
        if self.seeds.len() >= MAX_SEEDS {
            self.seeds.remove(0);
        }
        self.seeds.push(Seed::at(x, y, &mut self.rng));
    }

    /// Push nearby seeds outward from `(vx, vy)` to create a radial shockwave.
    pub(crate) fn shockwave(&mut self, vx: i32, vy: i32) {
        for s in self.seeds.iter_mut() {
            s.repel_from(vx, vy, 220, 4);
        }
    }

    /// Gently part nearby water cells around a moving cursor at `(vx, vy)`.
    pub(crate) fn hover_wake(&mut self, vx: i32, vy: i32) {
        for s in self.seeds.iter_mut() {
            s.nudge_from(vx, vy, 64, self.virtual_height);
        }
    }

    /// Reset the simulation back to `DEFAULT_SEEDS` with freshly generated positions and velocities.
    pub(crate) fn reset(&mut self) {
        self.seeds.clear();
        while self.seeds.len() < DEFAULT_SEEDS {
            self.seeds.push(Seed::random(&mut self.rng, self.virtual_height));
        }
    }

    pub(crate) fn palette(&self) -> Palette {
        self.palette
    }

    pub(crate) fn set_palette(&mut self, palette: Palette) {
        self.palette = palette;
    }

    pub(crate) fn cycle_palette(&mut self) -> Palette {
        self.palette = self.palette.next();
        self.palette
    }

    pub(crate) fn step(&mut self) {
        // 1. Move seeds in resolution-independent virtual coordinates
        for s in self.seeds.iter_mut() {
            s.advance(self.virtual_height);
        }
    }

    fn sample(&self, px: i32, py: i32, tick: i32) -> BltPixel {
        let mut d1 = i32::MAX;
        let mut d2 = i32::MAX;
        let mut nearest_dx = 0;
        let mut nearest_dy = 0;

        // Find closest (d1) and second-closest (d2) seed squared
        for s in self.seeds.iter() {
            let dx = px - s.x;
            let dy = py - s.y;
            let dist_sq = dx * dx + dy * dy;

            if dist_sq < d1 {
                d2 = d1;
                d1 = dist_sq;
                nearest_dx = dx;
                nearest_dy = dy;
            } else if dist_sq < d2 {
                d2 = dist_sq;
            }
        }

        // Displace coordinates & compute caustics in virtual space
        let disp_x = px + (nearest_dx >> 2);
        let disp_y = py + (nearest_dy >> 2);

        // Procedural background wave pattern warped by Voronoi displacement
        let wave = ((disp_x + tick) ^ (disp_y - tick)) & 0x3F;

        // Edge highlight (caustic ridge) where d1 and d2 are close
        let edge = (d2 - d1).clamp(0, 4096) >> 5;
        let foam = if edge < 18 { (18 - edge) * 10 } else { 0 };

        self.palette.shade(wave, foam)
    }

    pub(crate) fn render(&self, target: &mut [BltPixel], tick: i32) {
        // Fixed-point 16.16 scale factor from screen pixels -> virtual coordinates
        let scale_fp = ((VIRTUAL_W as i64) << 16) / self.width.max(1) as i64;
        let step = self.step;

        // 2. Render in adaptive step x step blocks
        for y in (0..self.height).step_by(step) {
            let py = ((y as i64 * scale_fp) >> 16) as i32;

            for x in (0..self.width).step_by(step) {
                let px = ((x as i64 * scale_fp) >> 16) as i32;
                let pixel = self.sample(px, py, tick);
                fill_block(target, self.width, self.height, x, y, step, pixel);
            }
        }
    }

    pub(crate) fn resize(&mut self, width: usize, height: usize) {
        let new_virtual_height = ((height as i64 * VIRTUAL_W as i64) / width.max(1) as i64).max(1) as i32;

        // Rescale seed Y positions proportionally so aspect-ratio switches stay seamless
        let old_vh = self.virtual_height.max(1) as i64;
        for s in self.seeds.iter_mut() {
            s.y = ((s.y as i64 * new_virtual_height as i64) / old_vh).clamp(0, new_virtual_height as i64) as i32;
        }

        self.width = width;
        self.height = height;
        self.virtual_height = new_virtual_height;
        self.step = (width / VIRTUAL_WIDTH).clamp(2, 4);
    }
}
