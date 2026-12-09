// src/water.rs

mod caustics;
mod palette;
mod ripple;
mod seed;
mod web;

use bounded_integer::BoundedI32;
pub use caustics::MID_WAVE_HEIGHT;
pub use caustics::WaveHeight;
pub use palette::Palette;
use ripple::RipplePool;
use seed::Rng;
use seed::Seed;
pub use seed::SeedCount;
use seed::SeedSet;
use strum::VariantArray;

use crate::geom::VIRTUAL_W;
use crate::geom::VIRTUAL_WIDTH;
use crate::geom::Viewport;
use crate::geom::VirtualDelta;
use crate::geom::VirtualPos;

/// Wave animation speed multiplier bounded to `0..=8`.
pub type WaveSpeed = BoundedI32<0, 8>;

const DEFAULT_SPEED: WaveSpeed = WaveSpeed::const_new::<1>();
const SHOCKWAVE_RADIUS: i32 = 220;
const SHOCKWAVE_SHIFT: u32 = 4;
const HOVER_WAKE_RADIUS: i32 = 64;

/// Active water rendering mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, VariantArray)]
pub enum ShaderMode {
    #[default]
    Caustics,
    PixelWeb,
}

impl ShaderMode {
    /// Toggle between dynamic Voronoi caustics and dual sliding-web pixel-art mode.
    #[must_use = "returns the toggled shader mode without mutating self"]
    #[expect(
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        reason = "VARIANTS.len() is non-zero and modulo guarantees valid index"
    )]
    pub const fn toggle(self) -> Self {
        let next = (self as usize).saturating_add(1) % Self::VARIANTS.len();
        Self::VARIANTS[next]
    }
}

/// Physical pointer interaction applied to the water simulation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaterImpulse {
    Grab(VirtualPos),
    Drag(VirtualPos),
    Release(VirtualDelta),
    DropSeed(VirtualPos),
    Splash { pos: VirtualPos, strength: i32 },
    Shockwave(VirtualPos),
    HoverWake(VirtualPos),
}

/// Real-time procedural Voronoi water caustics simulation and software renderer.
#[derive(Debug)]
pub struct WaterSim {
    viewport: Viewport,
    step: usize,
    mode: ShaderMode,
    palette: Palette,
    lights_on: bool,
    paused: bool,
    speed: WaveSpeed,
    tick: i32,
    rave_phase: u8,
    rng: Rng,
    seeds: SeedSet,
    grabbed: Option<Seed>,
    ripples: RipplePool,
}

impl WaterSim {
    /// Initialize a new zero-allocation water simulation for `viewport`.
    pub fn new(viewport: Viewport) -> Self {
        let mut rng = Rng::new(0x1337_CAFE);
        let seeds = SeedSet::new(&mut rng, viewport.virtual_height());
        let step = (viewport.screen().width() / VIRTUAL_WIDTH).clamp(2, 4);

        Self {
            viewport,
            step,
            mode: ShaderMode::default(),
            palette: Palette::default(),
            lights_on: true,
            paused: false,
            speed: DEFAULT_SPEED,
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

    pub const fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }

    pub const fn speed(&self) -> WaveSpeed {
        self.speed
    }

    pub const fn adjust_speed(&mut self, delta: i32) {
        self.speed = WaveSpeed::new_saturating(self.speed.get().saturating_add(delta));
    }

    #[must_use = "returns the newly active shader mode for callers inspecting state transitions"]
    pub const fn toggle_mode(&mut self) -> ShaderMode {
        self.mode = self.mode.toggle();
        self.mode
    }

    pub const fn seed_count(&self) -> SeedCount {
        let total = self.seeds.len().saturating_add(if self.grabbed.is_some() { 1 } else { 0 });
        SeedCount::new_saturating(total)
    }

    #[must_use = "returns the clamped active seed count after resizing"]
    pub fn adjust_seed_count(&mut self, delta: isize) -> SeedCount {
        self.release_grabbed(VirtualDelta::default());
        let target = SeedCount::new_saturating(self.seeds.len().saturating_add_signed(delta));
        self.seeds.resize_count(target, &mut self.rng, self.viewport.virtual_height())
    }

    pub const fn is_grabbing(&self) -> bool {
        self.grabbed.is_some()
    }

    /// Apply a physical pointer interaction to the water simulation.
    pub fn apply_impulse(&mut self, impulse: WaterImpulse) {
        match impulse {
            WaterImpulse::Grab(pos) => self.grab_nearest_seed(pos),
            WaterImpulse::Drag(pos) => self.drag_grabbed(pos),
            WaterImpulse::Release(delta) => self.release_grabbed(delta),
            WaterImpulse::DropSeed(pos) => self.spawn_seed(pos),
            WaterImpulse::Splash { pos, strength } => self.spawn_ripple(pos, strength),
            WaterImpulse::Shockwave(pos) => self.shockwave(pos),
            WaterImpulse::HoverWake(pos) => self.hover_wake(pos),
        }
    }

    #[expect(
        clippy::arithmetic_side_effects,
        reason = "jitter offset (-4..=4) and VIRTUAL_W bounds cannot overflow"
    )]
    fn spawn_seed(&mut self, pos: VirtualPos) {
        let r = self.rng.next_u32();
        let jx = ((r >> 8) % 9) as i32 - 4;
        let jy = ((r >> 16) % 9) as i32 - 4;
        let x = (pos.x + jx).clamp(1, VIRTUAL_W - 1);
        let y = (pos.y + jy).clamp(1, self.viewport.virtual_height().max(2) - 1);
        let seed = Seed::at(VirtualPos::new(x, y), &mut self.rng);
        if self.grabbed.is_some() && self.seed_count().get() >= seed::MAX_SEEDS {
            let _ = self.seeds.swap_remove(0);
        }
        self.seeds.push_or_replace_oldest(seed);
    }

    fn grab_nearest_seed(&mut self, pos: VirtualPos) {
        self.release_grabbed(VirtualDelta::default());
        let best = self
            .seeds
            .as_slice()
            .iter()
            .enumerate()
            .min_by_key(|&(_, s)| s.dist_sq_to(pos))
            .map(|(idx, _)| idx);

        if let Some(idx) = best
            && let Some(mut seed) = self.seeds.swap_remove(idx)
        {
            seed.drag_to(pos, self.viewport.virtual_height());
            self.grabbed = Some(seed);
        }
    }

    fn drag_grabbed(&mut self, pos: VirtualPos) {
        if let Some(seed) = &mut self.grabbed {
            seed.drag_to(pos, self.viewport.virtual_height());
        }
    }

    pub fn release_grabbed(&mut self, delta: VirtualDelta) {
        if let Some(mut seed) = self.grabbed.take() {
            seed.fling(delta);
            self.seeds.push_or_replace_oldest(seed);
        }
    }

    fn spawn_ripple(&mut self, pos: VirtualPos, strength: i32) {
        self.ripples.spawn(pos, self.viewport.virtual_height(), strength);
    }

    fn shockwave(&mut self, pos: VirtualPos) {
        for s in self.seeds.as_mut_slice() {
            s.repel_from(pos, SHOCKWAVE_RADIUS, SHOCKWAVE_SHIFT);
        }
    }

    fn hover_wake(&mut self, pos: VirtualPos) {
        if self.grabbed.is_some() {
            return;
        }
        let vh = self.viewport.virtual_height();
        for s in self.seeds.as_mut_slice() {
            s.nudge_from(pos, HOVER_WAKE_RADIUS, vh);
        }
    }

    pub fn reset(&mut self) {
        self.lights_on = true;
        self.paused = false;
        self.speed = DEFAULT_SPEED;
        self.rave_phase = 0;
        self.grabbed = None;
        self.ripples.clear();
        self.seeds.reset(&mut self.rng, self.viewport.virtual_height());
    }

    pub const fn lights_on(&self) -> bool {
        self.lights_on
    }

    pub const fn set_lights(&mut self, on: bool) {
        self.lights_on = on;
    }

    pub const fn palette(&self) -> Palette {
        self.palette
    }

    pub const fn set_palette(&mut self, palette: Palette) {
        self.palette = palette;
    }

    #[must_use = "returns the newly selected palette for callers inspecting state transitions"]
    pub const fn cycle_palette(&mut self) -> Palette {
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
            for s in self.seeds.as_mut_slice() {
                if s.is_boosted() {
                    s.advance(vh);
                    active = true;
                }
            }
            active
        } else {
            for s in self.seeds.as_mut_slice() {
                s.advance(vh);
            }
            self.ripples.step();
            self.tick = self.tick.wrapping_add(self.speed.get());
            true
        };

        if rave {
            self.rave_phase = self.rave_phase.wrapping_add(1);
            if self.rave_phase.is_multiple_of(8) {
                self.rave_pulse();
                dirty = true;
            }
        } else {
            self.rave_phase = 0;
        }
        dirty
    }

    /// Resize the simulation viewport and rescale seed coordinates proportionally.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::arithmetic_side_effects,
        reason = "old_vh is clamped to >= 1 and result is clamped to 0..=new_vh"
    )]
    pub fn resize(&mut self, new_viewport: Viewport) {
        let new_vh = i64::from(new_viewport.virtual_height());
        let old_vh = i64::from(self.viewport.virtual_height().max(1));
        for s in self.seeds.as_mut_slice().iter_mut().chain(self.grabbed.iter_mut()) {
            s.pos.y = (i64::from(s.pos.y).saturating_mul(new_vh) / old_vh).clamp(0, new_vh) as i32;
        }
        self.viewport = new_viewport;
        self.step = (new_viewport.screen().width() / VIRTUAL_WIDTH).clamp(2, 4);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::ScreenSize;

    #[test]
    fn seed_count_and_speed_clamp_to_bounded_ranges() {
        let mut sim = WaterSim::new(Viewport::new(ScreenSize::new_clamped(800, 600)));
        assert_eq!(sim.seed_count().get(), 24);
        assert_eq!(sim.adjust_seed_count(100).get(), 64);
        assert_eq!(sim.adjust_seed_count(-100).get(), 4);

        assert_eq!(sim.speed().get(), 1);
        sim.adjust_speed(50);
        assert_eq!(sim.speed().get(), 8);
        sim.adjust_speed(-50);
        assert_eq!(sim.speed().get(), 0);
    }

    #[test]
    fn wave_height_samples_within_valid_range() {
        let sim = WaterSim::new(Viewport::new(ScreenSize::new_clamped(800, 600)));
        for x in (0..=800).step_by(80) {
            for y in (0..=600).step_by(60) {
                let h = sim.wave_height_at(VirtualPos::new(x, y));
                assert!((0..=63).contains(&h.get()));
            }
        }
    }

    #[test]
    fn paused_simulation_advances_ripples_until_decayed() {
        let mut sim = WaterSim::new(Viewport::new(ScreenSize::new_clamped(800, 600)));
        sim.toggle_pause();
        assert!(!sim.advance(false));

        sim.apply_impulse(WaterImpulse::Splash {
            pos: VirtualPos::new(400, 300),
            strength: 10,
        });
        assert!(sim.advance(false));
        for _ in 0..10 {
            sim.advance(false);
        }
        assert!(!sim.advance(false));
    }

    #[test]
    fn rave_strobes_every_eight_frames_even_when_paused() {
        let mut sim = WaterSim::new(Viewport::new(ScreenSize::new_clamped(800, 600)));
        sim.toggle_pause();
        for frame in 1..=8 {
            let dirty = sim.advance(true);
            assert_eq!(dirty, frame == 8);
        }
    }

    #[test]
    fn grab_and_spawn_preserve_total_seed_count_and_drag_state() {
        let mut sim = WaterSim::new(Viewport::new(ScreenSize::new_clamped(800, 600)));
        let initial = sim.seed_count().get();

        sim.apply_impulse(WaterImpulse::Grab(VirtualPos::new(400, 300)));
        assert!(sim.is_grabbing());
        assert_eq!(sim.seed_count().get(), initial);

        sim.apply_impulse(WaterImpulse::DropSeed(VirtualPos::new(100, 100)));
        assert!(sim.is_grabbing());
        assert_eq!(sim.seed_count().get(), initial + 1);

        sim.apply_impulse(WaterImpulse::Release(VirtualDelta::new(6, -4)));
        assert!(!sim.is_grabbing());
        assert_eq!(sim.seed_count().get(), initial + 1);
    }
}
