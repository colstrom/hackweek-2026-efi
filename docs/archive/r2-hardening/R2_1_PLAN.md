# `r2.1` Type-Hardening & Arithmetic Safety Plan

## Context & Design Philosophy

This follow-up pass extends the `r2` architecture by pushing domain bounds, bitmasks, and discrete scales into the type system so invalid values are unrepresentable at compile time rather than guarded informally in hot paths:

- **Compile-time invariants over runtime trust:** Encode discrete states (`UiScale`), bitmasks (`Buttons` via `bitflags`), and numeric ranges (`TabletAxis`, `WaveHeight`, `SeedCount`, `WaveSpeed` via `bounded-integer`) directly in domain types.
- **Zero-cost `#![no_std]` compatibility:** Both `bitflags` (`2.13.2`) and `bounded-integer` (`0.6.2`) are configured with `default-features = false` for zero-heap `#![no_std]` usage on UEFI and future WASM targets.
- **Intentional `arithmetic_side_effects` resolution:**
  - Control, layout, HUD, and state-machine code uses bounded/saturating operations so `clippy::arithmetic_side_effects` passes organically.
  - Pure pixel-shader kernels (`caustics.rs`, `web.rs`, `ripple.rs`) take bounded domain types at entry and carry explicit `#[expect(clippy::arithmetic_side_effects, reason = "...")]` annotations documenting why intermediate polynomial math cannot overflow.
- **Chunked execution:** Every phase below is structured for a single focused commit and leaves `just check`, `just test`, `just lint`, and `just lint-intense` green.

---

## Global Invariants & Tooling Guardrails

1. **`#![no_std]` & zero-heap in `lib.rs`:** Dependencies added to `Cargo.toml` must disable default features (`default-features = false`) so `std` is never pulled into `lib.rs` or UEFI targets.
2. **File & block size discipline:** Keep source files around 180–200 lines and every fenced code block strictly under **250 lines** (placing `#[cfg(test)]` modules in separate blocks).
3. **Full verification gates:**
   - `just check`
   - `just test`
   - `just lint`
   - `just lint-intense` (targeting **0 warnings** across `--lib`, `aarch64-unknown-uefi`, and `x86_64-unknown-uefi`)

---

## Phase 1: `bitflags` (`Buttons`) & Discrete `UiScale` Enum

**Goal:** Replace manual bitmask constants with `bitflags` and replace untyped integer UI scaling (`2..=4`) with a discrete `UiScale` enum.

### Target Files
- `Cargo.toml`
- `src/input/pointer.rs`
- `src/uefi/tablet.rs`
- `src/gfx.rs`
- `src/hud.rs`
- `src/hud/banner.rs`
- `src/hud/cursor.rs`
- `src/hud/help.rs`
- `src/hud/swatch.rs`

### Changes
1. **Add dependencies (`Cargo.toml`):**
   - `bitflags = { version = "2.13.2", default-features = false }`
   - `bounded-integer = { version = "0.6.2", default-features = false }`
2. **Model `Buttons` with `bitflags!` (`src/input/pointer.rs`):**
   - Define `bitflags! { #[derive(Clone, Copy, Debug, PartialEq, Eq, Default)] pub struct Buttons: u8 { const LEFT = 0x01; const RIGHT = 0x02; const MIDDLE = 0x04; } }`.
   - Replace manual bit-twiddling (`next_buttons.0 & !self.buttons.0`) with `next_buttons.difference(self.buttons)` and `.contains(Buttons::LEFT)`.
   - Update `src/uefi/tablet.rs` to construct `Buttons::from_bits_truncate(...)`.
3. **Model `UiScale` as a discrete enum (`src/gfx.rs` & `src/hud/*`):**
   - Define `#[repr(usize)] #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum UiScale { X2 = 2, X3 = 3, X4 = 4 }` with `UiScale::from_width(width: usize) -> Self` and `pub const fn factor(self) -> usize`.
   - Update `Canvas::scale(&self) -> UiScale` and HUD layout calculations (`hud.rs`, `banner.rs`, `cursor.rs`, `help.rs`, `swatch.rs`) to use `UiScale` and saturating layout arithmetic so `clippy::arithmetic_side_effects` is satisfied cleanly across all UI code.

### Done Criteria
- Zero raw button bitmasks (`0x01`, `0x02`, `0x04`) remain outside `bitflags!`.
- `Canvas::scale()` returns `UiScale` instead of raw `usize`.
- `src/gfx.rs` and `src/hud/*` emit zero `arithmetic_side_effects` warnings under `cargo intense`.

---

## Phase 2: `bounded-integer` Domain Ranges (`TabletAxis`, `WaveHeight`, `SeedCount`, `WaveSpeed`)

**Goal:** Enforce numeric domain bounds at type boundaries using `bounded-integer` types and eliminate scattered `.clamp(...)` / bitmask assumptions.

### Target Files
- `src/input/pointer.rs`
- `src/water.rs`
- `src/water/seed.rs`
- `src/water/caustics.rs`
- `src/hud/cursor.rs`
- `src/hud.rs`
- `src/session.rs`

### Changes
1. **`TabletAxis` (`BoundedU16<0, 32767>`) in `src/input/pointer.rs`:**
   - Type `pub type TabletAxis = BoundedU16<0, 32767>;` (or a thin wrapper/alias with `TabletAxis::new_clamped(raw: u16) -> Self`) to explicitly document and enforce the QEMU USB HID tablet coordinate range (`0..=32767`) at the ingress boundary.
   - Update `scale_absolute` to accept `(TabletAxis, TabletAxis, ScreenSize)`, making the scaling invariant self-documenting.
2. **`WaveHeight` (`BoundedI32<0, 63>`) in `src/water/caustics.rs` & `src/hud/cursor.rs`:**
   - Type `pub type WaveHeight = BoundedI32<0, 63>;` with `pub const MID_WAVE_HEIGHT: WaveHeight = WaveHeight::new(32).unwrap();`.
   - Return `WaveHeight` from `WaterSim::wave_height_at` and pass `WaveHeight` inside `CursorRenderState` (eliminating the magic `32` fallback in `Session::render` and `draw_boat`).
3. **`SeedCount` (`BoundedUsize<4, 64>`) & `WaveSpeed` (`BoundedI32<0, 8>`) in `src/water/seed.rs` & `src/water.rs`:**
   - Replace raw `usize` / `i32` clamping in `WaterSim::adjust_seed_count` and `WaterSim::adjust_speed` with `BoundedUsize<4, 64>` and `BoundedI32<0, 8>`, exposing clean getters (`seed_count(&self) -> SeedCount`, `speed(&self) -> WaveSpeed`).

### Done Criteria
- `TabletAxis`, `WaveHeight`, `SeedCount`, and `WaveSpeed` enforce their domain ranges at the type level.
- No magic `32` wave-height midpoint or manual `0..=8` / `4..=64` clamping remains in `Session` or `WaterSim`.

---

## Phase 3: `arithmetic_side_effects` Resolution & Zero-Warning `cargo intense`

**Goal:** Bring `just lint-intense` down to **0 warnings** across `--lib` and both UEFI targets without disabling `clippy::arithmetic_side_effects`.

### Target Files
- `src/geom.rs`
- `src/input/pointer.rs`
- `src/input/tool.rs`
- `src/session.rs`
- `src/stack_buf.rs`
- `src/water.rs`
- `src/water/caustics.rs`
- `src/water/palette.rs`
- `src/water/ripple.rs`
- `src/water/seed.rs`
- `src/water/web.rs`

### Changes
1. **Use saturating/wrapping operations in control & geometry code (`geom.rs`, `pointer.rs`, `tool.rs`, `session.rs`, `stack_buf.rs`):**
   - Replace unchecked `+`, `-`, `*` in non-hot layout, pointer delta, and buffer indexing logic with `.saturating_add()`, `.saturating_sub()`, and `.saturating_mul()`.
2. **Document bounded polynomial kernels in `water/*` (`caustics.rs`, `palette.rs`, `ripple.rs`, `seed.rs`, `web.rs`):**
   - Add targeted `#[expect(clippy::arithmetic_side_effects, reason = "...")]` on pure pixel-math functions (`Palette::shade`, `Ripple::sample`, `WaterSim::nearest_voronoi_cells`, `WaterSim::sample_caustics`, `WaterSim::render`, `bake_toroidal_web`, `sample_web`) where inputs are guaranteed bounded by `VirtualPos` (`0..=800`), `WaveHeight` (`0..=63`), and `TILE` (`128`).

### Done Criteria
- `just check`, `just test`, `just lint`, and `just lint-intense` all exit `0` with **0 warnings**.
