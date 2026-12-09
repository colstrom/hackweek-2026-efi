// src/water/seed.rs

use crate::geom::VIRTUAL_W;
use crate::geom::VirtualDelta;
use crate::geom::VirtualPos;

pub(super) const DEFAULT_SEEDS: usize = 24;
pub(super) const MIN_SEEDS: usize = 4;
pub(super) const MAX_SEEDS: usize = 64;

const CRUISE_SPEED_LIMIT: i32 = 2;
const MAX_FLING_SPEED: i32 = 10;

const fn clamp_i32(val: i32, min: i32, max: i32) -> i32 {
    if val < min {
        min
    } else if val > max {
        max
    } else {
        val
    }
}

/// Minimal deterministic LCG PRNG without heap or OS entropy dependencies.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rng(u32);

impl Rng {
    pub(super) const fn new(seed: u32) -> Self {
        Self(seed)
    }

    pub(super) const fn next_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0
    }
}

/// 2D velocity vector in virtual shader units per frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) struct Velocity {
    pub(super) vx: i32,
    pub(super) vy: i32,
}

impl Velocity {
    pub(super) const ZERO: Self = Self { vx: 0, vy: 0 };

    pub(super) const fn from_fling(delta: VirtualDelta) -> Self {
        let mut vx = clamp_i32(delta.dx >> 1, -MAX_FLING_SPEED, MAX_FLING_SPEED);
        let mut vy = clamp_i32(delta.dy >> 1, -MAX_FLING_SPEED, MAX_FLING_SPEED);
        if vx == 0 && vy == 0 {
            vx = 1;
            vy = -1;
        }
        Self { vx, vy }
    }

    pub(super) const fn is_boosted(self) -> bool {
        self.vx.abs() > CRUISE_SPEED_LIMIT || self.vy.abs() > CRUISE_SPEED_LIMIT
    }

    pub(super) const fn apply_impulse(&mut self, dvx: i32, dvy: i32) {
        self.vx = clamp_i32(self.vx + dvx, -MAX_FLING_SPEED, MAX_FLING_SPEED);
        self.vy = clamp_i32(self.vy + dvy, -MAX_FLING_SPEED, MAX_FLING_SPEED);
    }

    pub(super) const fn dampen(&mut self) {
        if self.vx.abs() > CRUISE_SPEED_LIMIT {
            self.vx -= self.vx.signum();
        }
        if self.vy.abs() > CRUISE_SPEED_LIMIT {
            self.vy -= self.vy.signum();
        }
    }
}

/// Moving Voronoi cell center in virtual shader coordinates.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Seed {
    pub(super) pos: VirtualPos,
    pub(super) vel: Velocity,
}

impl Seed {
    pub(super) const fn random(rng: &mut Rng, virtual_height: i32) -> Self {
        let safe_vh = if virtual_height < 1 { 1 } else { virtual_height };
        let x = (rng.next_u32() % VIRTUAL_W.cast_unsigned()) as i32;
        let y = (rng.next_u32() % safe_vh.cast_unsigned()) as i32;
        Self::at(VirtualPos::new(x, y), rng)
    }

    pub(super) const fn at(pos: VirtualPos, rng: &mut Rng) -> Self {
        let r = rng.next_u32();
        let mut vx = ((r >> 8) % 5) as i32 - 2;
        let mut vy = ((r >> 16) % 5) as i32 - 2;
        if vx == 0 {
            vx = 1;
        }
        if vy == 0 {
            vy = -1;
        }
        Self {
            pos,
            vel: Velocity { vx, vy },
        }
    }

    pub(super) const fn dist_sq_to(&self, p: VirtualPos) -> i32 {
        let dx = self.pos.x - p.x;
        let dy = self.pos.y - p.y;
        dx * dx + dy * dy
    }

    pub(super) fn drag_to(&mut self, p: VirtualPos, virtual_height: i32) {
        self.pos.x = p.x.clamp(1, VIRTUAL_W - 1);
        self.pos.y = p.y.clamp(1, virtual_height.max(2) - 1);
        self.vel = Velocity::ZERO;
    }

    pub(super) const fn fling(&mut self, delta: VirtualDelta) {
        self.vel = Velocity::from_fling(delta);
    }

    pub(super) const fn is_boosted(&self) -> bool {
        self.vel.is_boosted()
    }

    pub(super) const fn repel_from(&mut self, center: VirtualPos, radius: i32, shift: u32) {
        let dx = self.pos.x - center.x;
        let dy = self.pos.y - center.y;
        let dist_sq = dx * dx + dy * dy;
        if dist_sq > 0 && dist_sq < radius * radius {
            self.vel.apply_impulse(dx >> shift, dy >> shift);
        }
    }

    pub(super) fn nudge_from(&mut self, center: VirtualPos, radius: i32, virtual_height: i32) {
        let dx = self.pos.x - center.x;
        let dy = self.pos.y - center.y;
        let dist_sq = dx * dx + dy * dy;
        if dist_sq > 0 && dist_sq < radius * radius {
            self.pos.x = (self.pos.x + dx.signum()).clamp(1, VIRTUAL_W - 1);
            self.pos.y = (self.pos.y + dy.signum()).clamp(1, virtual_height.max(2) - 1);
        }
    }

    pub(super) fn advance(&mut self, virtual_height: i32) {
        self.pos.x += self.vel.vx;
        self.pos.y += self.vel.vy;
        if self.pos.x <= 0 || self.pos.x >= VIRTUAL_W {
            self.vel.vx = -self.vel.vx;
            self.pos.x = self.pos.x.clamp(0, VIRTUAL_W);
        }
        if self.pos.y <= 0 || self.pos.y >= virtual_height {
            self.vel.vy = -self.vel.vy;
            self.pos.y = self.pos.y.clamp(0, virtual_height);
        }
        self.vel.dampen();
    }
}

/// Fixed-capacity `[Seed; 64]` storage eliminating heap allocation.
#[derive(Debug)]
pub(super) struct SeedSet {
    items: [Seed; MAX_SEEDS],
    len: usize,
}

impl SeedSet {
    pub(super) fn new(rng: &mut Rng, virtual_height: i32) -> Self {
        let mut items = [Seed::default(); MAX_SEEDS];
        for slot in items.iter_mut().take(DEFAULT_SEEDS) {
            *slot = Seed::random(rng, virtual_height);
        }
        Self { items, len: DEFAULT_SEEDS }
    }

    pub(super) const fn len(&self) -> usize {
        self.len
    }

    pub(super) fn as_slice(&self) -> &[Seed] {
        self.items.get(..self.len).unwrap_or(&[])
    }

    pub(super) fn as_mut_slice(&mut self) -> &mut [Seed] {
        self.items.get_mut(..self.len).unwrap_or(&mut [])
    }

    pub(super) fn resize_count(&mut self, target: usize, rng: &mut Rng, virtual_height: i32) -> usize {
        let clamped = target.clamp(MIN_SEEDS, MAX_SEEDS);
        while self.len < clamped {
            if let Some(slot) = self.items.get_mut(self.len) {
                *slot = Seed::random(rng, virtual_height);
            }
            self.len += 1;
        }
        self.len = clamped;
        self.len
    }

    /// Remove and return the seed at `index`, swapping the last element into place.
    pub(super) fn swap_remove(&mut self, index: usize) -> Option<Seed> {
        let removed = *self.items.get(index)?;
        self.len = self.len.saturating_sub(1);
        let tail = *self.items.get(self.len)?;
        if let Some(slot) = self.items.get_mut(index) {
            *slot = tail;
        }
        Some(removed)
    }

    /// Insert `seed`, evicting the oldest entry if the fixed buffer is full.
    pub(super) fn push_or_replace_oldest(&mut self, seed: Seed) {
        if self.len >= MAX_SEEDS {
            self.items.copy_within(1..MAX_SEEDS, 0);
            if let Some(last) = self.items.last_mut() {
                *last = seed;
            }
        } else {
            if let Some(slot) = self.items.get_mut(self.len) {
                *slot = seed;
            }
            self.len += 1;
        }
    }

    pub(super) fn reset(&mut self, rng: &mut Rng, virtual_height: i32) {
        for slot in self.items.iter_mut().take(DEFAULT_SEEDS) {
            *slot = Seed::random(rng, virtual_height);
        }
        self.len = DEFAULT_SEEDS;
    }
}
