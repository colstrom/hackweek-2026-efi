// src/water/ripple.rs

use crate::geom::VIRTUAL_WIDTH;
use crate::geom::VirtualPos;

const VIRTUAL_W: i32 = VIRTUAL_WIDTH as i32;
const MAX_RIPPLES: usize = 8;

/// Expanding circular wavefront in virtual shader coordinates.
#[derive(Clone, Copy)]
struct Ripple {
    pos: VirtualPos,
    radius: i32,
    strength: i32,
}

impl Ripple {
    const fn new(pos: VirtualPos, strength: i32) -> Self {
        Self { pos, radius: 6, strength }
    }

    fn step(&mut self) -> bool {
        self.radius += 5;
        self.strength -= 2;
        self.strength > 0
    }

    /// Compute radial UV displacement `(dx, dy)` and foam boost near this ripple's wavefront.
    #[inline]
    fn sample(&self, p: VirtualPos) -> (i32, i32, i32) {
        let dx = p.x - self.pos.x;
        let dy = p.y - self.pos.y;
        let dist_sq = dx * dx + dy * dy;
        let r = self.radius;
        let band = 18;
        let min_r = (r - band).max(0);
        let max_r = r + band;

        if dist_sq < min_r * min_r || dist_sq > max_r * max_r || dist_sq == 0 {
            return (0, 0, 0);
        }

        // Approximate |dist - r| without `sqrt`: |dist^2 - r^2| / (2 * r)
        let ring_delta = (dist_sq - r * r).abs() / (2 * r.max(1));
        if ring_delta >= band {
            return (0, 0, 0);
        }

        let falloff = ((band - ring_delta) * self.strength) / band;
        let warp_x = (dx * falloff) / (r.max(1) * 4);
        let warp_y = (dy * falloff) / (r.max(1) * 4);
        let foam = falloff >> 1;
        (warp_x, warp_y, foam)
    }
}

/// Fixed-capacity pool of active click ripples without heap allocation.
#[derive(Default)]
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
        if let Some(weakest) = self.slots.iter_mut().min_by_key(|s| s.map(|r| r.strength).unwrap_or(0)) {
            *weakest = Some(ripple);
        }
    }

    /// Advance all active ripples, returning `true` if any ripple is still active.
    pub(super) fn step(&mut self) -> bool {
        let mut any_active = false;
        for slot in self.slots.iter_mut() {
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
    pub(super) fn clear(&mut self) {
        self.slots = [None; MAX_RIPPLES];
    }

    /// Accumulate total `(warp_x, warp_y, foam_boost)` across all active ripples at `p`.
    #[inline]
    pub(super) fn sample(&self, p: VirtualPos) -> (i32, i32, i32) {
        self.slots.iter().flatten().fold((0, 0, 0), |(wx, wy, foam), ripple| {
            let (dx, dy, df) = ripple.sample(p);
            (wx + dx, wy + dy, foam + df)
        })
    }
}
