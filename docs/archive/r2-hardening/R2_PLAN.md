# `r2` Architecture & Refactoring Plan

## Context & Design Philosophy

This project is transitioning from `r1` ("make it work, clean up obvious boundaries") to `r2` ("make it right"):

- **Nothing is sacred:** Only externally observable behavior and invariants are preserved; internal types, module boundaries, and ownership models may be freely reshaped.
- **WASM-ready core boundary:** `src/lib.rs` (`#![no_std]`, zero-allocation) must own the entire platform-agnostic application state machine (`Session`), input interpretation, and rendering pipeline. Platform hosts (`src/main.rs` for UEFI, future `wasm32-unknown-unknown` host) must be thin I/O adapters that feed events in, execute returned `HostCommand`s, and present the rendered `Canvas`.
- **Type-driven invariants ("parse, don't validate"):** Encode domain bounds, non-empty dimensions, and physics concepts into small `#[repr(transparent)]` or `Copy` value types so invalid states are unrepresentable and hot paths avoid scattered `.max(1)` / `.clamp(...)` guards.
- **Chunked execution:** Every phase below is designed to be completed independently in a single focused session, leaving `just check`, `just lint`, `just lint-intense`, and `just test` green.

---

## Global Invariants & Tooling Guardrails

1. **`#![no_std]` & zero-heap in `lib.rs`:** No `alloc` in core library modules (`geom`, `gfx`, `hud`, `input`, `session`, `stack_buf`, `water`).
2. **No `unsafe` in `lib.rs`:** `#![deny(unsafe_code)]` remains enforced across the core library.
3. **Lint compliance:** All changes must pass:
   - `just test` (`cargo nextest run --lib --tests`)
   - `just lint` (`clippy -D warnings` on `--lib` and both UEFI targets)
   - `just lint-intense` (`cargo intense`, `cargo intense-aarch64`, `cargo intense-x86_64`)
4. **Fix minor `r1` leftovers opportunistically:**
   - Replace `::uefi::helpers::init().unwrap()` in `src/main.rs` with `.expect("failed to initialize UEFI helpers")`.
   - Return `Err(core::fmt::Error)` on overflow in `StackBuf::write_str` (`src/stack_buf.rs`).
   - Make `Rng::next_u32` a `const fn` in `src/water/seed.rs` and reuse it in `src/water/web.rs` instead of duplicating the LCG formula.

---

## Phase 1: Expressive `water` Physics & Grab Ownership

**Goal:** Eliminate "magic math" tuples, unnamed constants, and fragile raw index tracking in `src/water/`.

### Target Files
- `src/water.rs`
- `src/water/caustics.rs`
- `src/water/ripple.rs`
- `src/water/seed.rs`
- `src/water/web.rs`

### Changes
1. **Replace raw `(i32, i32, i32)` ripple samples with `WaveSample` (`src/water/ripple.rs`):**
   - Define `pub(super) struct WaveSample { pub warp: VirtualDelta, pub foam: i32 }` deriving `Default`, `Clone`, `Copy`.
   - Implement `core::ops::Add` and `core::iter::Sum` for `WaveSample` so `RipplePool::sample` becomes `.flatten().map(|r| r.sample(p)).sum()`.
   - Replace magic numbers (`18`, `4`, `>> 1`) with named constants (`RIPPLE_BAND_WIDTH`, `RIPPLE_WARP_DIVISOR`, etc.).
2. **Model seed velocity & physics constants explicitly (`src/water/seed.rs`):**
   - Introduce `Velocity { pub vx: i32, pub vy: i32 }` with named methods (`is_boosted()`, `dampen()`, `from_fling(delta)`), replacing scattered `vx.abs() > 2` checks.
   - Extract named constants for physics radii and damping thresholds (`MAX_FLING_SPEED`, `CRUISE_SPEED_LIMIT`, `SHOCKWAVE_RADIUS`, `HOVER_WAKE_RADIUS`).
   - Make `Rng::next_u32` `const fn` and reuse `Rng` inside `bake_toroidal_web` (`src/water/web.rs`).
3. **Eliminate index-based `grabbed: Option<usize>` fragility (`src/water.rs`):**
   - Replace `grabbed: Option<usize>` with `grabbed: Option<Seed>` (extracting the grabbed seed out of `SeedSet` on grab and pushing it back on release), OR assign monotonic `SeedId(u16)` identifiers.
   - Extracting `Option<Seed>` removes index invalidation across `adjust_seed_count` / `spawn_seed` and removes `if self.grabbed != Some(idx)` branching in `WaterSim::advance` and `hover_wake`.
4. **Make `caustics.rs` read as a clear pipeline:**
   - Extract a pure helper `nearest_voronoi_cells(&self, p: VirtualPos) -> VoronoiHit { d1: i32, d2: i32, nearest_offset: VirtualDelta }` shared by `sample_caustics` and `wave_height_at`.
   - Name caustic edge thresholds and bit-shift constants (`CAUSTIC_EDGE_MAX_DIST_SQ`, `CAUSTIC_EDGE_WIDTH`, `WAVE_HEIGHT_MASK`).
5. **Introduce `WaterImpulse` (`src/water.rs`):**
   - Define `pub enum WaterImpulse`:
     - `Grab(VirtualPos)`
     - `Drag(VirtualPos)`
     - `Release(VirtualDelta)`
     - `DropSeed(VirtualPos)`
     - `Splash { pos: VirtualPos, strength: i32 }`
     - `Shockwave(VirtualPos)`
     - `HoverWake(VirtualPos)`
   - Add `WaterSim::apply_impulse(&mut self, impulse: WaterImpulse)` as the single entry point for pointer-driven physics interactions.

### Done Criteria
- No `(i32, i32, i32)` sample tuples remain in `src/water/`.
- `WaterSim` has no raw `usize` index into `SeedSet` stored across frames.
- Existing `water` unit tests pass and new tests cover `WaterImpulse` and `WaveSample` summation.

---

## Phase 2: Non-Empty Geometry & Single-Source-of-Truth HUD Layout

**Goal:** Make degenerate `0x0` screen dimensions unrepresentable and unify HUD rendering with HUD hit-testing.

### Target Files
- `src/geom.rs`
- `src/gfx.rs`
- `src/hud.rs`
- `src/hud/banner.rs`
- `src/hud/cursor.rs`
- `src/hud/help.rs`
- `src/hud/swatch.rs`

### Changes
1. **Non-empty `ScreenSize` (`src/geom.rs`):**
   - Back `ScreenSize` with `NonZeroUsize` (`width: NonZeroUsize`, `height: NonZeroUsize`), providing `ScreenSize::new(w: usize, h: usize) -> Option<Self>` and `ScreenSize::new_clamped(w: usize, h: usize) -> Self` (clamping `0` to `1` for infallible hardware/host boundaries).
   - Remove `ScreenSize::is_empty()` and eliminate all `if screen.is_empty()` / `.max(1)` division guards in `Viewport`, `hud`, `cursor`, `banner`, `swatch`, `pointer`, and `caustics`.
2. **Unify `TopBarLayout` rendering & hit-testing (`src/hud/banner.rs`, `src/hud.rs`):**
   - Replace hardcoded column-offset math (`col_rect(22, 6)`, `col_rect(50, 10)`, etc.) with a declarative segment layout computed from formatted segment lengths.
   - Each interactive segment pairs its `Rect` with its `InputCommand` (left-click and optional right-click), so `hud::render` and `hud::hit_test_top_banner` iterate over the exact same layout data.
3. **Structured HUD & Cursor render inputs (`src/hud.rs`, `src/hud/cursor.rs`):**
   - Group cursor draw parameters into `pub struct CursorRenderState { pub pos: ScreenPos, pub tool: PointerTool, pub wave_height: i32, pub left_down: bool, pub right_down: bool }` to replace the 6-argument `draw_cursor` signature.

### Done Criteria
- Zero `.is_empty()` checks on `ScreenSize` anywhere in the codebase.
- Changing any HUD badge text or separator automatically updates its clickable `Rect` without manual column adjustments.
- `top_banner_hit_targets_match_layout` and `swatch_hit_test_selects_last_palette` pass.

---

## Phase 3: Domain-Scoped Commands & `Session` Extraction (WASM Seam)

**Goal:** Untangle `Action` by responsibility, absorb `src/pointer_dispatch.rs` into `lib.rs`, and slim `src/main.rs` down to a pure UEFI host loop.

### Target Files
- `src/input/action.rs` -> `src/input/command.rs`
- `src/input.rs`
- `src/session.rs` (new module in `lib.rs`)
- `src/lib.rs`
- `src/pointer_dispatch.rs` (remove)
- `src/main.rs`
- `src/uefi/keyboard.rs`

### Changes
1. **Split `Action` into domain-scoped command enums (`src/input/command.rs`):**
   - `SimCommand`: `TogglePause`, `Reset`, `ToggleShaderMode`, `AdjustSpeed(i32)`, `SetPalette(Palette)`, `CyclePalette`, `AdjustSeeds(isize)`.
   - `UiCommand`: `ToggleHud`, `ToggleHelp`, `Escape`, `ToggleLights`, `ToggleRave`, `CycleTool`, `ToggleInvertScroll`.
   - `HostCommand`: `Quit`, `StepResolution(isize)`, `CycleFrameCap`, `PersistInvertScroll(bool)`.
   - Top-level `InputCommand`: `Sim(SimCommand)`, `Ui(UiCommand)`, `Host(HostCommand)` (with `From` impls for ergonomic construction).
2. **Create `Session` in `src/session.rs` (exported from `lib.rs`):**
   - Own all platform-agnostic state currently scattered across `App` in `src/main.rs`:
     - `viewport: Viewport`
     - `water: WaterSim`
     - `pointer: Pointer`
     - `lights: LightSwitch`
     - `tool: PointerTool`
     - `show_hud: bool`
     - `show_help: bool`
     - `invert_scroll: bool`
     - `step_count: u32`
   - Expose a clean host-facing API:
     - `Session::new(screen: ScreenSize, invert_scroll: bool) -> Self`
     - `Session::handle_command(&mut self, cmd: InputCommand) -> Option<HostCommand>`
     - `Session::handle_pointer(&mut self, event: PointerEvent) -> Option<HostCommand>` (absorbs `pointer_dispatch.rs` without needing 9 parameters)
     - `Session::tick(&mut self) -> bool` (advances `lights`, `water`, and `step_count`; returns `dirty`)
     - `Session::resize(&mut self, old_screen: ScreenSize, new_screen: ScreenSize)`
     - `Session::render(&self, canvas: &mut Canvas<'_>, telemetry: &FrameTelemetry)`
3. **Slim down `src/main.rs` & delete `src/pointer_dispatch.rs`:**
   - `App` in `src/main.rs` retains only UEFI resources (`Display`, `FrameClock`, `FrameCap`, `Option<UsbTablet>`) and `Session`.
   - `App` delegates all input/tick/render calls to `Session` and executes any returned `HostCommand` (`Quit`, `StepResolution`, `CycleFrameCap`, `PersistInvertScroll`).

### Done Criteria
- `src/pointer_dispatch.rs` is deleted.
- `src/main.rs` contains zero simulation, HUD, or pointer-tool coordination logic.
- Full interactive flows (HUD badge clicks, tool switching, scroll inversion, pause/rave state sync) are unit-tested on the host via `Session` under `cargo test --lib`.
