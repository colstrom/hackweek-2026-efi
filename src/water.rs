// src/water.rs

mod caustics;
mod palette;
mod ripple;
mod seed;
mod web;

pub use palette::Palette;
use ripple::RipplePool;
use seed::Rng;
use seed::Seed;
use seed::SeedSet;
use strum::VariantArray;

use crate::geom::VIRTUAL_W;
use crate::geom::VIRTUAL_WIDTH;
use crate::geom::Viewport;
use crate::geom::VirtualDelta;
use crate::geom::VirtualPos;

/// Active water rendering mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, VariantArray)]
pub enum ShaderMode {
    #[default]
    Caustics,
    PixelWeb,
}

impl ShaderMode {
    /// Toggle between dynamic Voronoi caustics and dual sliding-web pixel-art mode.
    pub const fn toggle(self) -> Self {
        let next = (self as usize + 1) % Self::VARIANTS.len();
        Self::VARIANTS[next]
    }
}

/// Real-time procedural Voronoi water caustics simulation and software renderer.
pub struct WaterSim {
    viewport: Viewport,
    step: usize,
    mode: ShaderMode,
    palette: Palette,
    lights_on: bool,
    paused: bool,
    speed: i32,
    tick: i32,
    rave_phase: u8,
    rng: Rng,
    seeds: SeedSet,
    grabbed: Option<usize>,
    ripples: RipplePool,
}

impl WaterSim {
    /// Initialize a new zero-allocation water simulation for `viewport`.
    pub fn new(viewport: Viewport) -> Self {
        let mut rng = Rng::new(0x1337_CAFE);
        let seeds = SeedSet::new(&mut rng, viewport.virtual_height());
        let step = (viewport.screen().width / VIRTUAL_WIDTH).clamp(2, 4);

        Self {
            viewport,
            step,
            mode: ShaderMode::default(),
            palette: Palette::default(),
            lights_on: true,
            paused: false,
            speed: 1,
            tick: 0,
            rave_phase: 0,
            rng,
            seeds,
            grabbed: None,
            ripples: RipplePool::default(),
        }
    }

    pub const fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }

    pub const fn speed(&self) -> i32 {
        self.speed
    }

    pub fn adjust_speed(&mut self, delta: i32) {
        self.speed = (self.speed + delta).clamp(0, 8);
    }

    pub fn toggle_mode(&mut self) -> ShaderMode {
        self.mode = self.mode.toggle();
        self.mode
    }

    pub const fn seed_count(&self) -> usize {
        self.seeds.len()
    }

    pub fn adjust_seed_count(&mut self, delta: isize) -> usize {
        self.grabbed = None;
        let target = self.seeds.len().saturating_add_signed(delta);
        self.seeds.resize_count(target, &mut self.rng, self.viewport.virtual_height())
    }

    pub fn spawn_seed(&mut self, pos: VirtualPos) {
        let r = self.rng.next_u32();
        let jx = ((r >> 8) % 9) as i32 - 4;
        let jy = ((r >> 16) % 9) as i32 - 4;
        let x = (pos.x + jx).clamp(1, VIRTUAL_W - 1);
        let y = (pos.y + jy).clamp(1, self.viewport.virtual_height().max(2) - 1);
        if self.seeds.push_or_replace_oldest(Seed::at(VirtualPos::new(x, y), &mut self.rng)) {
            self.grabbed = None;
        }
    }

    pub const fn is_grabbing(&self) -> bool {
        self.grabbed.is_some()
    }

    pub fn grab_nearest_seed(&mut self, pos: VirtualPos) {
        let best = self
            .seeds
            .as_slice()
            .iter()
            .enumerate()
            .min_by_key(|&(_, s)| s.dist_sq_to(pos))
            .map(|(idx, _)| idx);

        self.grabbed = best;
        if let Some(idx) = best {
            self.seeds.as_mut_slice()[idx].drag_to(pos, self.viewport.virtual_height());
        }
    }

    pub fn drag_grabbed(&mut self, pos: VirtualPos) {
        if let Some(idx) = self.grabbed
            && let Some(seed) = self.seeds.as_mut_slice().get_mut(idx)
        {
            seed.drag_to(pos, self.viewport.virtual_height());
        }
    }

    pub fn release_grabbed(&mut self, delta: VirtualDelta) {
        if let Some(idx) = self.grabbed.take()
            && let Some(seed) = self.seeds.as_mut_slice().get_mut(idx)
        {
            seed.fling(delta);
        }
    }

    pub fn spawn_ripple(&mut self, pos: VirtualPos, strength: i32) {
        self.ripples.spawn(pos, self.viewport.virtual_height(), strength);
    }

    pub fn shockwave(&mut self, pos: VirtualPos) {
        for s in self.seeds.as_mut_slice().iter_mut() {
            s.repel_from(pos, 220, 4);
        }
    }

    pub fn hover_wake(&mut self, pos: VirtualPos) {
        if self.grabbed.is_some() {
            return;
        }
        let vh = self.viewport.virtual_height();
        for s in self.seeds.as_mut_slice().iter_mut() {
            s.nudge_from(pos, 64, vh);
        }
    }

    pub fn reset(&mut self) {
        self.lights_on = true;
        self.paused = false;
        self.speed = 1;
        self.rave_phase = 0;
        self.grabbed = None;
        self.ripples.clear();
        self.seeds.reset(&mut self.rng, self.viewport.virtual_height());
    }

    pub const fn lights_on(&self) -> bool {
        self.lights_on
    }

    pub fn set_lights(&mut self, on: bool) {
        self.lights_on = on;
    }

    pub const fn palette(&self) -> Palette {
        self.palette
    }

    pub fn set_palette(&mut self, palette: Palette) {
        self.palette = palette;
    }

    pub fn cycle_palette(&mut self) -> Palette {
        self.palette = self.palette.next();
        self.palette
    }

    /// Pulse lights and hop to a different palette (for light-switch rave mode).
    pub fn rave_pulse(&mut self) {
        self.lights_on = !self.lights_on;
        let prev = self.palette;
        for _ in 0..4 {
            let next = Palette::from_hash(self.rng.next_u32());
            if next != prev {
                self.palette = next;
                break;
            }
        }
    }

    /// Advance simulation state by one frame, returning `true` if any visible state changed.
    pub fn advance(&mut self, rave: bool) -> bool {
        let vh = self.viewport.virtual_height();
        let mut dirty = if self.paused {
            let mut active = self.ripples.step();
            for (idx, s) in self.seeds.as_mut_slice().iter_mut().enumerate() {
                if self.grabbed != Some(idx) && s.is_boosted() {
                    s.advance(vh);
                    active = true;
                }
            }
            active
        } else {
            for (idx, s) in self.seeds.as_mut_slice().iter_mut().enumerate() {
                if self.grabbed != Some(idx) {
                    s.advance(vh);
                }
            }
            self.ripples.step();
            self.tick = self.tick.wrapping_add(self.speed);
            true
        };

        if rave {
            self.rave_phase = self.rave_phase.wrapping_add(1);
            if (self.rave_phase & 7) == 0 {
                self.rave_pulse();
                dirty = true;
            }
        } else {
            self.rave_phase = 0;
        }
        dirty
    }

    /// Resize the simulation viewport and rescale seed coordinates proportionally.
    pub fn resize(&mut self, new_viewport: Viewport) {
        let new_vh = new_viewport.virtual_height() as i64;
        let old_vh = self.viewport.virtual_height().max(1) as i64;
        for s in self.seeds.as_mut_slice().iter_mut() {
            s.pos.y = ((s.pos.y as i64 * new_vh) / old_vh).clamp(0, new_vh) as i32;
        }
        self.viewport = new_viewport;
        self.step = (new_viewport.screen().width / VIRTUAL_WIDTH).clamp(2, 4);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::ScreenSize;

    #[test]
    fn seed_count_clamps_to_bounds() {
        let mut sim = WaterSim::new(Viewport::new(ScreenSize::new(800, 600)));
        assert_eq!(sim.seed_count(), 24);
        assert_eq!(sim.adjust_seed_count(100), 64);
        assert_eq!(sim.adjust_seed_count(-100), 4);
    }

    #[test]
    fn paused_simulation_advances_ripples_until_decayed() {
        let mut sim = WaterSim::new(Viewport::new(ScreenSize::new(800, 600)));
        sim.toggle_pause();
        assert!(!sim.advance(false));

        sim.spawn_ripple(VirtualPos::new(400, 300), 10);
        assert!(sim.advance(false));
        for _ in 0..10 {
            sim.advance(false);
        }
        assert!(!sim.advance(false));
    }

    #[test]
    fn rave_strobes_every_eight_frames_even_when_paused() {
        let mut sim = WaterSim::new(Viewport::new(ScreenSize::new(800, 600)));
        sim.toggle_pause();
        for frame in 1..=8 {
            let dirty = sim.advance(true);
            assert_eq!(dirty, frame == 8);
        }
    }

    #[test]
    fn spawn_seed_preserves_grab_until_buffer_shifts() {
        let mut sim = WaterSim::new(Viewport::new(ScreenSize::new(800, 600)));
        sim.grab_nearest_seed(VirtualPos::new(400, 300));
        assert!(sim.is_grabbing());

        sim.spawn_seed(VirtualPos::new(100, 100));
        assert!(sim.is_grabbing());

        sim.adjust_seed_count(64);
        sim.grab_nearest_seed(VirtualPos::new(400, 300));
        sim.spawn_seed(VirtualPos::new(100, 100));
        assert!(!sim.is_grabbing());
    }
}
