// src/water/ripple.rs

use core::iter::Sum;
use core::ops::Add;

use crate::geom::VIRTUAL_W;
use crate::geom::VirtualDelta;
use crate::geom::VirtualPos;

const MAX_RIPPLES: usize = 8;
const INITIAL_RIPPLE_RADIUS: i32 = 6;
const RIPPLE_EXPANSION_STEP: i32 = 5;
const RIPPLE_DECAY_STEP: i32 = 2;
const RIPPLE_BAND_WIDTH: i32 = 18;
const RIPPLE_WARP_DIVISOR: i32 = 4;

/// Accumulated UV displacement and foam contribution from water ripples at a sample point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) struct WaveSample {
    pub(super) warp: VirtualDelta,
    pub(super) foam: i32,
}

impl Add for WaveSample {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            warp: VirtualDelta::new(self.warp.dx.saturating_add(rhs.warp.dx), self.warp.dy.saturating_add(rhs.warp.dy)),
            foam: self.foam.saturating_add(rhs.foam),
        }
    }
}

impl Sum for WaveSample {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::default(), Add::add)
    }
}

/// Expanding circular wavefront in virtual shader coordinates.
#[derive(Clone, Copy, Debug)]
struct Ripple {
    pos: VirtualPos,
    radius: i32,
    strength: i32,
}

impl Ripple {
    const fn new(pos: VirtualPos, strength: i32) -> Self {
        Self {
            pos,
            radius: INITIAL_RIPPLE_RADIUS,
            strength,
        }
    }

    const fn step(&mut self) -> bool {
        self.radius = self.radius.saturating_add(RIPPLE_EXPANSION_STEP);
        self.strength = self.strength.saturating_sub(RIPPLE_DECAY_STEP);
        self.strength > 0
    }

    /// Compute radial UV displacement and foam boost near this ripple's wavefront.
    #[inline]
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "coordinates (0..=800), radius, and safe_r >= 1 are bounded"
    )]
    const fn sample(&self, p: VirtualPos) -> WaveSample {
        let dx = p.x - self.pos.x;
        let dy = p.y - self.pos.y;
        let dist_sq = dx * dx + dy * dy;
        let r = self.radius;
        let min_r = if r > RIPPLE_BAND_WIDTH { r - RIPPLE_BAND_WIDTH } else { 0 };
        let max_r = r + RIPPLE_BAND_WIDTH;

        if dist_sq < min_r * min_r || dist_sq > max_r * max_r || dist_sq == 0 {
            return WaveSample {
                warp: VirtualDelta::new(0, 0),
                foam: 0,
            };
        }

        // Approximate |dist - r| without `sqrt`: |dist^2 - r^2| / (2 * r)
        let safe_r = if r < 1 { 1 } else { r };
        let ring_delta = (dist_sq - r * r).abs() / (2 * safe_r);
        if ring_delta >= RIPPLE_BAND_WIDTH {
            return WaveSample {
                warp: VirtualDelta::new(0, 0),
                foam: 0,
            };
        }

        let falloff = ((RIPPLE_BAND_WIDTH - ring_delta) * self.strength) / RIPPLE_BAND_WIDTH;
        let denom = safe_r * RIPPLE_WARP_DIVISOR;
        let warp = VirtualDelta::new((dx * falloff) / denom, (dy * falloff) / denom);
        WaveSample { warp, foam: falloff >> 1 }
    }
}

/// Fixed-capacity pool of active click ripples without heap allocation.
#[derive(Debug, Default)]
pub(super) struct RipplePool {
    slots: [Option<Ripple>; MAX_RIPPLES],
}

impl RipplePool {
    /// Spawn a new ripple at virtual coordinates `pos` with initial `strength`.
    pub(super) fn spawn(&mut self, pos: VirtualPos, virtual_height: i32, strength: i32) {
        let clamped = VirtualPos::new(pos.x.clamp(0, VIRTUAL_W), pos.y.clamp(0, virtual_height.max(1)));
        let ripple = Ripple::new(clamped, strength);
        if let Some(empty) = self.slots.iter_mut().find(|s| s.is_none()) {
            *empty = Some(ripple);
            return;
        }
        // Replace the weakest active ripple when all slots are busy.
        if let Some(weakest) = self.slots.iter_mut().min_by_key(|s| s.map_or(0, |r| r.strength)) {
            *weakest = Some(ripple);
        }
    }

    /// Advance all active ripples, returning `true` if any ripple is still active.
    pub(super) fn step(&mut self) -> bool {
        let mut any_active = false;
        for slot in &mut self.slots {
            if let Some(ripple) = slot {
                if ripple.step() {
                    any_active = true;
                } else {
                    *slot = None;
                }
            }
        }
        any_active
    }

    /// Clear all active ripples.
    pub(super) const fn clear(&mut self) {
        self.slots = [None; MAX_RIPPLES];
    }

    /// Accumulate total UV warp and foam boost across all active ripples at `p`.
    #[inline]
    pub(super) fn sample(&self, p: VirtualPos) -> WaveSample {
        self.slots.iter().flatten().map(|ripple| ripple.sample(p)).sum()
    }
}
