# `r2` & `r2.1` Co-Change Retrospective & Architectural Insights

## Why Co-Change Analysis?

Static module trees show **compile-time imports**, whereas commit co-change patterns show **behavioral coupling**—which files mutate together when requirements shift, and which direction drives those changes. Tracking edit propagation across `r2` and `r2.1` surfaced four concrete structural signals.

---

## 1. Confirmed Success: `Session` as a Platform Shock Absorber

- **Observation:** Once `Session` (`src/session.rs`) was extracted in `r2`, the entire `r2.1` type-hardening pass (`UiScale`, `TabletAxis`, `WaveSpeed`, `SeedCount`, `WaveHeight`) required **zero** changes to `src/main.rs` and only a single constructor update (`Buttons::from_bits_truncate`) in `src/uefi/tablet.rs`.
- **Takeaway:** The boundary between `#![no_std]` core (`lib.rs`) and hardware adapters (`main.rs` + `uefi/*`) is clean and stable. A future `wasm32-unknown-unknown` host can bind directly to `Session` and `Canvas<'_>` without introducing `#[cfg(target_arch = "wasm32")]` branches inside `lib.rs`.

---

## 2. Co-Change Hotspot: `src/hud.rs` ↔ `src/hud/banner.rs`

- **Observation:** Every change to top-bar badges (`Action` -> `InputCommand`, `speed`/`seeds` -> `WaveSpeed`/`SeedCount`, `UiScale`) required synchronized edits in both `src/hud.rs` and `src/hud/banner.rs`.
- **Root Cause:** Ownership of the top status pill is split across two layers:
  - `src/hud/banner.rs` computes segment `Rect`s and `InputCommand` hit targets from `TOP_SEGMENTS`.
  - `src/hud.rs` independently formats the rendered string (`write!(top, ...)`).
- **Direction of Fix:** Collapse formatting and hit-box geometry into `src/hud/banner.rs` so each segment formats its own slice into `StackBuf` and records its exact `Rect` in a single pass.

---

## 3. Facade vs. Implementation Mixing: `src/water.rs` ↔ `src/water/*`

- **Observation:** Introducing `WaveHeight` in `src/water/caustics.rs` and `SeedCount` in `src/water/seed.rs` bubbled upward through `pub use` re-exports in `src/water.rs` and outward into `hud.rs`, `hud/cursor.rs`, and `session.rs`. Meanwhile, `src/water.rs` (~315 lines) mixes module facade re-exports with `WaterSim` state-machine logic.
- **Root Cause:** `WaterSim` lives in the parent facade file (`src/water.rs`) while its core value types (`WaveHeight`, `SeedCount`, `Palette`) live in child modules, creating bidirectional coupling between `water.rs` and its submodules.
- **Direction of Fix:** Extract `WaterSim` and `WaterImpulse` into `src/water/sim.rs`, leaving `src/water.rs` as a pure, concise module facade (`mod ...; pub use ...;`).

---

## 4. `#[expect(..., reason = "...")]` as Executable Invariant Documentation

- **Observation:** Resolving `clippy::arithmetic_side_effects`, `indexing_slicing`, and `cast_possible_truncation` under `cargo intense` separated arithmetic into two distinct categories:
  1. **Control & layout math:** Made safe by construction via `NonZeroUsize`, `UiScale`, `BoundedU16`/`BoundedI32`/`BoundedUsize`, `.saturating_*()`, and `.get_mut()`.
  2. **Innermost shader kernels (`caustics.rs`, `web.rs`, `ripple.rs`):** Kept fast and readable with explicit `#[expect(..., reason = "...")]` attributes documenting the exact numerical bounds (`0..=800`, `0..=63`, `128x128`).
- **Takeaway:** Because `unfulfilled_lint_expectations = "warn"` is enabled, every `#[expect]` acts as a compiler-verified contract that warns immediately if future refactoring invalidates the assumption.
