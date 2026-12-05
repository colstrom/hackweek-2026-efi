// src/voronoi_water.rs

mod palette;
mod ripple;
mod seed;
mod web;

use alloc::vec::Vec;

pub(crate) use palette::Palette;
use ripple::RipplePool;
use seed::Seed;
use uefi::proto::console::gop::BltPixel;
use web::SlidingWeb;

use crate::VIRTUAL_WIDTH;

const VIRTUAL_W: i32 = VIRTUAL_WIDTH as i32;
const DEFAULT_SEEDS: usize = 24;
const MIN_SEEDS: usize = 4;
const MAX_SEEDS: usize = 64;

/// Active water rendering mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum ShaderMode {
    #[default]
    Caustics,
    PixelWeb,
}

impl ShaderMode {
    /// Toggle between dynamic Voronoi caustics and dual sliding-web pixel-art mode.
    pub(crate) fn toggle(self) -> Self {
        match self {
            Self::Caustics => Self::PixelWeb,
            Self::PixelWeb => Self::Caustics,
        }
    }
}

fn fill_block(target: &mut [BltPixel], width: usize, height: usize, x: usize, y: usize, step: usize, pixel: BltPixel) {
    let max_dy = step.min(height - y);
    let max_dx = step.min(width - x);
    for dy in 0..max_dy {
        let row = (y + dy) * width + x;
        target[row..row + max_dx].fill(pixel);
    }
}

/// Real-time procedural Voronoi water caustics simulation and software renderer.
pub(crate) struct VoronoiWater {
    width: usize,
    height: usize,
    virtual_height: i32,
    step: usize,
    mode: ShaderMode,
    palette: Palette,
    lights_on: bool,
    rng: u32,
    seeds: Vec<Seed>,
    grabbed: Option<usize>,
    ripples: RipplePool,
    web: SlidingWeb,
}

impl VoronoiWater {
    /// Initialize a new water simulation sized for a `width x height` framebuffer.
    pub(crate) fn new(width: usize, height: usize) -> Self {
        let virtual_height = ((height as i64 * VIRTUAL_W as i64) / width.max(1) as i64) as i32;
        let step = (width / VIRTUAL_WIDTH).clamp(2, 4);

        let mut rng: u32 = 0x1337_CAFE;
        let seeds = (0..DEFAULT_SEEDS).map(|_| Seed::random(&mut rng, virtual_height)).collect();
        let web = SlidingWeb::new(&mut rng);

        Self {
            width,
            height,
            virtual_height,
            step,
            mode: ShaderMode::default(),
            palette: Palette::default(),
            lights_on: true,
            rng,
            seeds,
            grabbed: None,
            ripples: RipplePool::default(),
            web,
        }
    }

    /// Toggle between Voronoi caustics and dual sliding-web pixel-art mode.
    pub(crate) fn toggle_mode(&mut self) -> ShaderMode {
        self.mode = self.mode.toggle();
        self.mode
    }

    /// Return the active number of Voronoi seeds.
    pub(crate) fn seed_count(&self) -> usize {
        self.seeds.len()
    }

    /// Adjust the active seed count by `delta`, clamped to `MIN_SEEDS..=MAX_SEEDS`.
    pub(crate) fn adjust_seed_count(&mut self, delta: isize) -> usize {
        self.grabbed = None;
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

    /// Spawn a new seed near virtual coordinates `(vx, vy)` with subtle jitter to prevent stacking.
    pub(crate) fn spawn_seed(&mut self, vx: i32, vy: i32) {
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let jx = ((self.rng >> 8) % 9) as i32 - 4;
        let jy = ((self.rng >> 16) % 9) as i32 - 4;
        let x = (vx + jx).clamp(1, VIRTUAL_W - 1);
        let y = (vy + jy).clamp(1, self.virtual_height.max(2) - 1);
        if self.seeds.len() >= MAX_SEEDS {
            self.seeds.remove(0);
            self.grabbed = None;
        }
        self.seeds.push(Seed::at(x, y, &mut self.rng));
    }

    /// Return `true` if a seed is currently grabbed by the pointer.
    pub(crate) fn is_grabbing(&self) -> bool {
        self.grabbed.is_some()
    }

    /// Grab the Voronoi seed owning the cell under `(vx, vy)`.
    pub(crate) fn grab_nearest_seed(&mut self, vx: i32, vy: i32) {
        let best = self
            .seeds
            .iter()
            .enumerate()
            .min_by_key(|&(_, s)| s.dist_sq_to(vx, vy))
            .map(|(idx, _)| idx);

        self.grabbed = best;
        if let Some(idx) = best {
            self.seeds[idx].drag_to(vx, vy, self.virtual_height);
        }
    }

    /// Move the currently grabbed seed to `(vx, vy)`.
    pub(crate) fn drag_grabbed(&mut self, vx: i32, vy: i32) {
        if let Some(idx) = self.grabbed
            && let Some(seed) = self.seeds.get_mut(idx)
        {
            seed.drag_to(vx, vy, self.virtual_height);
        }
    }

    /// Release the currently grabbed seed and fling it with velocity `(dvx, dvy)`.
    pub(crate) fn release_grabbed(&mut self, dvx: i32, dvy: i32) {
        if let Some(idx) = self.grabbed.take()
            && let Some(seed) = self.seeds.get_mut(idx)
        {
            seed.fling(dvx, dvy);
        }
    }

    /// Spawn an expanding circular ripple wavefront at `(vx, vy)`.
    pub(crate) fn spawn_ripple(&mut self, vx: i32, vy: i32, strength: i32) {
        let x = vx.clamp(0, VIRTUAL_W);
        let y = vy.clamp(0, self.virtual_height.max(1));
        self.ripples.spawn(x, y, strength);
    }

    /// Push nearby seeds outward from `(vx, vy)` to create a radial shockwave.
    pub(crate) fn shockwave(&mut self, vx: i32, vy: i32) {
        for s in self.seeds.iter_mut() {
            s.repel_from(vx, vy, 220, 4);
        }
    }

    /// Gently part nearby water cells around a moving cursor at `(vx, vy)`.
    pub(crate) fn hover_wake(&mut self, vx: i32, vy: i32) {
        if self.grabbed.is_some() {
            return;
        }
        for s in self.seeds.iter_mut() {
            s.nudge_from(vx, vy, 64, self.virtual_height);
        }
    }

    /// Reset the simulation back to `DEFAULT_SEEDS` with freshly generated positions and velocities.
    pub(crate) fn reset(&mut self) {
        self.lights_on = true;
        self.grabbed = None;
        self.ripples.clear();
        self.seeds.clear();
        while self.seeds.len() < DEFAULT_SEEDS {
            self.seeds.push(Seed::random(&mut self.rng, self.virtual_height));
        }
    }

    /// Return whether ambient lighting is currently enabled.
    pub(crate) fn lights_on(&self) -> bool {
        self.lights_on
    }

    /// Set ambient lighting directly.
    pub(crate) fn set_lights(&mut self, on: bool) {
        self.lights_on = on;
    }

    /// Return the active color palette.
    pub(crate) fn palette(&self) -> Palette {
        self.palette
    }

    /// Switch directly to `palette`.
    pub(crate) fn set_palette(&mut self, palette: Palette) {
        self.palette = palette;
    }

    /// Cycle to the next color palette and return it.
    pub(crate) fn cycle_palette(&mut self) -> Palette {
        self.palette = self.palette.next();
        self.palette
    }

    /// Hop to a different palette using the internal PRNG state (for light-switch rave mode).
    pub(crate) fn rave_pulse(&mut self) {
        self.lights_on = !self.lights_on;
        let prev = self.palette;
        for _ in 0..4 {
            self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
            let next = Palette::from_hash(self.rng);
            if next != prev {
                self.palette = next;
                break;
            }
        }
    }

    /// Sample the local wave height (`0..=63`) at virtual coordinates `(vx, vy)`.
    pub(crate) fn wave_height_at(&self, vx: i32, vy: i32, tick: i32) -> i32 {
        let mut d1 = i32::MAX;
        let mut nearest_dx = 0;
        let mut nearest_dy = 0;
        for s in self.seeds.iter() {
            let dx = vx - s.x;
            let dy = vy - s.y;
            let dist_sq = dx * dx + dy * dy;
            if dist_sq < d1 {
                d1 = dist_sq;
                nearest_dx = dx;
                nearest_dy = dy;
            }
        }
        let (rw_x, rw_y, _) = self.ripples.sample(vx, vy);
        let disp_x = vx + (nearest_dx >> 2) + rw_x;
        let disp_y = vy + (nearest_dy >> 2) + rw_y;
        ((disp_x + tick) ^ (disp_y - tick)) & 0x3F
    }

    /// Advance all Voronoi seeds and active ripples by one simulation tick.
    pub(crate) fn step(&mut self) {
        for (idx, s) in self.seeds.iter_mut().enumerate() {
            if self.grabbed != Some(idx) {
                s.advance(self.virtual_height);
            }
        }
        self.ripples.step();
    }

    /// Advance and damp active shockwave impulses and expanding ripples while paused.
    pub(crate) fn step_impulses(&mut self) -> bool {
        let mut active = self.ripples.step();
        for (idx, s) in self.seeds.iter_mut().enumerate() {
            if self.grabbed != Some(idx) && s.is_boosted() {
                s.advance(self.virtual_height);
                active = true;
            }
        }
        active
    }

    fn apply_lighting(&self, mut pixel: BltPixel) -> BltPixel {
        if !self.lights_on {
            pixel.red >>= 2;
            pixel.green >>= 2;
            pixel.blue >>= 2;
        }
        pixel
    }

    fn sample(&self, px: i32, py: i32, tick: i32) -> BltPixel {
        let mut d1 = i32::MAX;
        let mut d2 = i32::MAX;
        let mut nearest_dx = 0;
        let mut nearest_dy = 0;

        for s in self.seeds.iter() {
            let dx = px - s.x;
            let dy = py - s.y;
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

        let (rw_x, rw_y, r_foam) = self.ripples.sample(px, py);
        let disp_x = px + (nearest_dx >> 2) + rw_x;
        let disp_y = py + (nearest_dy >> 2) + rw_y;
        let wave = ((disp_x + tick) ^ (disp_y - tick)) & 0x3F;
        let edge = (d2 - d1).clamp(0, 4096) >> 5;
        let foam = (if edge < 18 { (18 - edge) * 10 } else { 0 }) + r_foam;
        self.apply_lighting(self.palette.shade(wave, foam))
    }

    /// Render the active water shader into target.
    pub(crate) fn render(&self, target: &mut [BltPixel], tick: i32) {
        let scale_fp = ((VIRTUAL_W as i64) << 16) / self.width.max(1) as i64;
        let step = match self.mode {
            ShaderMode::Caustics => self.step,
            ShaderMode::PixelWeb => (self.width / 1280).clamp(1, 2),
        };

        for y in (0..self.height).step_by(step) {
            let py = ((y as i64 * scale_fp) >> 16) as i32;

            for x in (0..self.width).step_by(step) {
                let px = ((x as i64 * scale_fp) >> 16) as i32;
                let pixel = match self.mode {
                    ShaderMode::Caustics => self.sample(px, py, tick),
                    ShaderMode::PixelWeb => {
                        let (rw_x, rw_y, r_foam) = self.ripples.sample(px, py);
                        let raw = self
                            .web
                            .sample((x / step) as i32, (y / step) as i32, tick, rw_x, rw_y, r_foam, self.palette);
                        self.apply_lighting(raw)
                    }
                };
                fill_block(target, self.width, self.height, x, y, step, pixel);
            }
        }
    }

    /// Resize the simulation viewport and rescale seed coordinates proportionally.
    pub(crate) fn resize(&mut self, width: usize, height: usize) {
        let new_virtual_height = ((height as i64 * VIRTUAL_W as i64) / width.max(1) as i64).max(1) as i32;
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
