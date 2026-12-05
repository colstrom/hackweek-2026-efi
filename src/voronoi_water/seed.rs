// src/voronoi_water/seed.rs

use super::VIRTUAL_W;

/// Moving Voronoi cell center in virtual shader coordinates.
#[derive(Clone, Copy)]
pub(super) struct Seed {
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) vx: i32,
    pub(super) vy: i32,
}

impl Seed {
    /// Spawn a seed at a pseudo-random virtual position and non-zero velocity.
    pub(super) fn random(rng: &mut u32, virtual_height: i32) -> Self {
        *rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = (*rng % VIRTUAL_W as u32) as i32;
        *rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let y = (*rng % virtual_height.max(1) as u32) as i32;
        Self::at(x, y, rng)
    }

    /// Spawn a seed at `(x, y)` with a pseudo-random initial velocity.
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

    /// Return squared distance in virtual coordinates from this seed to `(px, py)`.
    pub(super) fn dist_sq_to(&self, px: i32, py: i32) -> i32 {
        let dx = self.x - px;
        let dy = self.y - py;
        dx * dx + dy * dy
    }

    /// Pin this seed directly to `(x, y)` while grabbed by the pointer.
    pub(super) fn drag_to(&mut self, x: i32, y: i32, virtual_height: i32) {
        self.x = x.clamp(1, VIRTUAL_W - 1);
        self.y = y.clamp(1, virtual_height.max(2) - 1);
        self.vx = 0;
        self.vy = 0;
    }

    /// Impart release velocity `(dvx, dvy)` when flung, ensuring non-zero drift if released still.
    pub(super) fn fling(&mut self, dvx: i32, dvy: i32) {
        self.vx = (dvx >> 1).clamp(-10, 10);
        self.vy = (dvy >> 1).clamp(-10, 10);
        if self.vx == 0 && self.vy == 0 {
            self.vx = 1;
            self.vy = -1;
        }
    }

    /// Return `true` if this seed currently has shockwave velocity above normal drift speed.
    pub(super) fn is_boosted(&self) -> bool {
        self.vx.abs() > 2 || self.vy.abs() > 2
    }

    /// Apply a radial velocity impulse away from `(cx, cy)` when within `radius`.
    pub(super) fn repel_from(&mut self, cx: i32, cy: i32, radius: i32, shift: u32) {
        let dx = self.x - cx;
        let dy = self.y - cy;
        let dist_sq = dx * dx + dy * dy;
        if dist_sq > 0 && dist_sq < radius * radius {
            self.vx = (self.vx + (dx >> shift)).clamp(-10, 10);
            self.vy = (self.vy + (dy >> shift)).clamp(-10, 10);
        }
    }

    /// Nudge position by 1 virtual unit away from `(cx, cy)` when within `radius`.
    pub(super) fn nudge_from(&mut self, cx: i32, cy: i32, radius: i32, virtual_height: i32) {
        let dx = self.x - cx;
        let dy = self.y - cy;
        let dist_sq = dx * dx + dy * dy;
        if dist_sq > 0 && dist_sq < radius * radius {
            self.x = (self.x + dx.signum()).clamp(1, VIRTUAL_W - 1);
            self.y = (self.y + dy.signum()).clamp(1, virtual_height.max(2) - 1);
        }
    }

    /// Step position, bounce off virtual screen bounds, and damp boosted velocities back to cruising speed.
    pub(super) fn advance(&mut self, virtual_height: i32) {
        self.x += self.vx;
        self.y += self.vy;
        if self.x <= 0 || self.x >= VIRTUAL_W {
            self.vx = -self.vx;
            self.x = self.x.clamp(0, VIRTUAL_W);
        }
        if self.y <= 0 || self.y >= virtual_height {
            self.vy = -self.vy;
            self.y = self.y.clamp(0, virtual_height);
        }
        if self.vx.abs() > 2 {
            self.vx -= self.vx.signum();
        }
        if self.vy.abs() > 2 {
            self.vy -= self.vy.signum();
        }
    }
}
