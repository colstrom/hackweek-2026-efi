// src/water/seed.rs

use crate::geom::VIRTUAL_W;
use crate::geom::VirtualDelta;
use crate::geom::VirtualPos;

pub(super) const DEFAULT_SEEDS: usize = 24;
pub(super) const MIN_SEEDS: usize = 4;
pub(super) const MAX_SEEDS: usize = 64;

/// Minimal deterministic LCG PRNG without heap or OS entropy dependencies.
#[derive(Clone, Copy)]
pub(super) struct Rng(u32);

impl Rng {
    pub(super) const fn new(seed: u32) -> Self {
        Self(seed)
    }

    pub(super) fn next_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        self.0
    }
}

/// Moving Voronoi cell center in virtual shader coordinates.
#[derive(Clone, Copy, Default)]
pub(super) struct Seed {
    pub(super) pos: VirtualPos,
    pub(super) vx: i32,
    pub(super) vy: i32,
}

impl Seed {
    pub(super) fn random(rng: &mut Rng, virtual_height: i32) -> Self {
        let x = (rng.next_u32() % VIRTUAL_W as u32) as i32;
        let y = (rng.next_u32() % virtual_height.max(1) as u32) as i32;
        Self::at(VirtualPos::new(x, y), rng)
    }

    pub(super) fn at(pos: VirtualPos, rng: &mut Rng) -> Self {
        let r = rng.next_u32();
        let mut vx = ((r >> 8) % 5) as i32 - 2;
        let mut vy = ((r >> 16) % 5) as i32 - 2;
        if vx == 0 {
            vx = 1;
        }
        if vy == 0 {
            vy = -1;
        }
        Self { pos, vx, vy }
    }

    pub(super) const fn dist_sq_to(&self, p: VirtualPos) -> i32 {
        let dx = self.pos.x - p.x;
        let dy = self.pos.y - p.y;
        dx * dx + dy * dy
    }

    pub(super) fn drag_to(&mut self, p: VirtualPos, virtual_height: i32) {
        self.pos.x = p.x.clamp(1, VIRTUAL_W - 1);
        self.pos.y = p.y.clamp(1, virtual_height.max(2) - 1);
        self.vx = 0;
        self.vy = 0;
    }

    pub(super) fn fling(&mut self, delta: VirtualDelta) {
        self.vx = (delta.dx >> 1).clamp(-10, 10);
        self.vy = (delta.dy >> 1).clamp(-10, 10);
        if self.vx == 0 && self.vy == 0 {
            self.vx = 1;
            self.vy = -1;
        }
    }

    pub(super) const fn is_boosted(&self) -> bool {
        self.vx.abs() > 2 || self.vy.abs() > 2
    }

    pub(super) fn repel_from(&mut self, center: VirtualPos, radius: i32, shift: u32) {
        let dx = self.pos.x - center.x;
        let dy = self.pos.y - center.y;
        let dist_sq = dx * dx + dy * dy;
        if dist_sq > 0 && dist_sq < radius * radius {
            self.vx = (self.vx + (dx >> shift)).clamp(-10, 10);
            self.vy = (self.vy + (dy >> shift)).clamp(-10, 10);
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
        self.pos.x += self.vx;
        self.pos.y += self.vy;
        if self.pos.x <= 0 || self.pos.x >= VIRTUAL_W {
            self.vx = -self.vx;
            self.pos.x = self.pos.x.clamp(0, VIRTUAL_W);
        }
        if self.pos.y <= 0 || self.pos.y >= virtual_height {
            self.vy = -self.vy;
            self.pos.y = self.pos.y.clamp(0, virtual_height);
        }
        if self.vx.abs() > 2 {
            self.vx -= self.vx.signum();
        }
        if self.vy.abs() > 2 {
            self.vy -= self.vy.signum();
        }
    }
}

/// Fixed-capacity `[Seed; 64]` storage eliminating heap allocation.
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
        &self.items[..self.len]
    }

    pub(super) fn as_mut_slice(&mut self) -> &mut [Seed] {
        &mut self.items[..self.len]
    }

    pub(super) fn resize_count(&mut self, target: usize, rng: &mut Rng, virtual_height: i32) -> usize {
        let clamped = target.clamp(MIN_SEEDS, MAX_SEEDS);
        while self.len < clamped {
            self.items[self.len] = Seed::random(rng, virtual_height);
            self.len += 1;
        }
        self.len = clamped;
        self.len
    }

    /// Insert `seed`, returning `true` if the buffer was full and shifted existing indices down.
    pub(super) fn push_or_replace_oldest(&mut self, seed: Seed) -> bool {
        if self.len >= MAX_SEEDS {
            self.items.copy_within(1..MAX_SEEDS, 0);
            self.items[MAX_SEEDS - 1] = seed;
            true
        } else {
            self.items[self.len] = seed;
            self.len += 1;
            false
        }
    }

    pub(super) fn reset(&mut self, rng: &mut Rng, virtual_height: i32) {
        for slot in self.items.iter_mut().take(DEFAULT_SEEDS) {
            *slot = Seed::random(rng, virtual_height);
        }
        self.len = DEFAULT_SEEDS;
    }
}
