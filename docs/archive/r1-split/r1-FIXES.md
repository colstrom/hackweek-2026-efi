## Post-Rework Audit & Follow-Up Tasks

### 1. Behavioral Discrepancies to Fix
- **Rave strobe speed while paused (`src/water.rs`):** In `WaterSim::advance`, `self.tick` only increments when `!self.paused`. When paused with `rave == true`, `(self.tick & 7) == 0` stays constantly true if `tick` paused on a multiple of 8 (pulsing every frame instead of every 8 frames) or never triggers if `tick` paused on a non-multiple of 8. Track a dedicated `rave_phase: u8` counter (or advance a separate counter during `advance(rave)`) so rave pulses consistently every 8 frames regardless of `self.paused` or `self.speed`.
- **Unconditional `self.grabbed = None` in `WaterSim::spawn_seed` (`src/water.rs`):** `spawn_seed` currently clears `self.grabbed = None` unconditionally, whereas the original implementation only cleared `self.grabbed` when `self.seeds.len() >= MAX_SEEDS` (because `push_or_replace_oldest` shifts indices down by 1). Only clear `self.grabbed` when the seed array is full and shifts.

### 2. Documentation & Hygiene Cleanups
- **Deduplicate `VIRTUAL_W` (`src/geom.rs`, `src/water*.rs`):** `const VIRTUAL_W: i32 = VIRTUAL_WIDTH as i32;` is currently redefined in `src/water.rs`, `src/water/caustics.rs`, `src/water/ripple.rs`, and `src/water/seed.rs`. Export it once from `geom.rs` (or use `Viewport::virtual_width()`).
