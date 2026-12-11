# `r1` Architecture & Refactoring Plan

## 1. Design Goals & Principles

- **Host-Testable, Platform-Agnostic Core (`src/lib.rs`):** Keep all math, rendering, HUD layout, and input state machines in `#![no_std]` modules with **zero `uefi` imports**. This enables fast native unit tests (`cargo test --lib`) on the host machine and keeps the core portable to future targets (such as WASM or embedded framebuffers) without rewriting domain logic.
- **100% Zero-Allocation Core:** Eliminate `alloc` from `lib.rs` by replacing dynamic collections with bounded fixed-capacity storage (`[Seed; 64]`) and compile-time `const`-baked lookup tables (`WEB_A`, `WEB_B`).
- **Type-Safe Coordinate Spaces:** Prevent mixing screen pixels, virtual shader coordinates, and raw HID axes via distinct newtypes (`ScreenPos`, `VirtualPos`, `ScreenSize`).
- **Single Source of Truth:** Unify HUD rendering and click hit-testing around measured `Rect` bounds, consolidate simulation state (`tick`, `speed`, `paused`, `lights_on`) inside `WaterSim`, and leverage `strum` + `bytemuck` to eliminate manual enum cycling and byte-packing boilerplate.

---

## 2. Target Module Topology (`r1`)

Single-package split into a pure library (`src/lib.rs`) and a thin UEFI binary (`src/main.rs`):

```text
src/
├── lib.rs                  # Pure #![no_std], zero-alloc library root (host-testable)
├── geom.rs                 # ScreenPos, VirtualPos, ScreenSize, VirtualSize, Rect, Viewport
├── gfx.rs                  # Pixel (BGRX/RGBA), Canvas<'a>, fill/dim/glyph primitives
├── input/
│   ├── mod.rs              # Re-exports Pointer, PointerEvent, Action, LightSwitch, PointerTool
│   ├── action.rs           # Semantic Action enum
│   ├── lights.rs           # LightSwitch + rapid-flip rave state machine
│   ├── pointer.rs          # Unified screen-space Pointer (handles Absolute & Relative HID)
│   └── tool.rs             # PointerTool (strum-derived cycling & labels)
├── water/
│   ├── mod.rs              # WaterSim (owns tick, speed, paused, lights, seeds, ripples, mode)
│   ├── palette.rs          # Palette (strum-derived), Rgb/Pixel shading
│   ├── ripple.rs           # Fixed-capacity RipplePool ([Option<Ripple>; 8])
│   ├── seed.rs             # Seed physics, repulsion, hover wake, fixed [Seed; 64] storage
│   └── web.rs              # Compile-time const-baked 128x128 toroidal SlidingWeb
├── hud/
│   ├── mod.rs              # HudState (takes platform_banner: &str), declarative layout & hit-testing
│   ├── cursor.rs           # 16x16 arrow, open/closed hand, and wave-bobbing boat sprites
│   ├── glyph.rs            # 8x8 bitmap font table
│   ├── help.rs             # Centered controls & shortcuts modal
│   └── swatch.rs           # Palette swatches + rave banner layout & hit-testing
│
├── main.rs                 # #![no_main] UEFI entry point + thin App event/render loop
└── uefi/                   # Thin hardware adapters (the ONLY modules importing `uefi::*`)
    ├── mod.rs              # Error types (`thiserror`) & hardware facade
    ├── clock.rs            # CNTVCT_EL0 / RDTSC cycle counter & FrameMetrics snapshot
    ├── display.rs          # GOP mode switching & zero-copy BltPixel <-> Pixel cast
    ├── keyboard.rs         # SimpleTextInput -> Action mapper
    ├── nvram.rs            # Compile-time UUIDv8 + bytemuck POD variable persistence
    ├── tablet.rs           # UsbIo async interrupt driver (context-pinned AtomicU64, no globals)
    └── mouse.rs            # (Future) UsbIo boot-protocol mouse emitting PointerEvent::Relative
```

### Dependency Rules

- `geom` & `gfx` → **no** internal dependencies.
- `input`, `water`, `hud` → depend **only** on `geom`, `gfx`, and `no_std`-compatible crates (`bytemuck`, `strum`, `itertools`).
- `uefi/*` → translates UEFI protocols into `lib.rs` types (`Pixel`, `PointerEvent`, `Action`).
- `main.rs` → wires `uefi/*` → `input` → `water` → `hud` → `Display`.

---

## 3. Target Dependencies (`Cargo.toml`)

```toml
[dependencies]
bytemuck = { version = "1", features = ["derive", "min_const_generics"] }
itertools = { version = "0.14", default-features = false }
log = "0.4.35"
strum = { version = "0.27", default-features = false, features = ["derive"] }
thiserror = { version = "2", default-features = false }
uefi = { version = "0.41.0", features = ["alloc", "global_allocator", "logger", "qemu"] }
uefi-raw = "0.17.0"
```

---

## 4. Incremental Implementation Roadmap

Each phase is scoped to ~45–90 minutes and leaves the binary compiling and runnable in QEMU (`just run-aarch64` / `just run-x86_64`).

### Phase 1: Geometry, Framebuffer `Canvas`, & `lib.rs` Split
- **Goal:** Establish `src/lib.rs`, introduce coordinate newtypes, and eliminate `(buffer, width, height)` signature spam and duplicated glyph blitting.
- [ ] Create `src/geom.rs` with `ScreenPos`, `VirtualPos`, `ScreenSize`, `Rect` (`contains(ScreenPos) -> bool`), and `Viewport` (`to_virtual(ScreenPos) -> VirtualPos`).
- [ ] Create `src/gfx.rs` with `#[repr(C)] struct Pixel` (`bytemuck::Pod`, defaulting to `BGRX` for GOP with an optional `RGBA` channel layout for WASM), `ui_scale(width)`, `Canvas<'a>`, `fill_rect`, `dim_rect`, and a single unified `draw_glyph` / `draw_text` helper.
- [ ] Expose `geom` and `gfx` from `src/lib.rs` and verify `cargo test --lib` runs natively on the host.

### Phase 2: Unified `Pointer` & Input Pipeline (`src/input/`)
- **Goal:** Decouple raw HID device reports from screen-space cursor math so `usb-mouse` can plug in alongside `usb-tablet`.
- [ ] Define `PointerEvent::Absolute { x, y, buttons, wheel }` and `PointerEvent::Relative { dx, dy, buttons, wheel }`.
- [ ] Implement `Pointer` in `src/input/pointer.rs` to maintain `ScreenPos`, compute single-frame button rising edges, clamp relative deltas, and project to `(VirtualPos, VirtualDelta)` via `Viewport`.
- [ ] Move `Action`, `LightSwitch`, and `PointerTool` (using `strum::EnumIter` / `AsRefStr`) into `src/input/`.
- [ ] Add host unit tests for absolute axis scaling, relative delta clamping, button edge detection, and `LightSwitch` rave trigger timing.

### Phase 3: Zero-Alloc Simulation Engine (`src/water/`)
- **Goal:** Make `WaterSim` self-contained and remove all heap allocations from water simulation.
- [ ] Convert `SlidingWeb` tables (`web_a`, `web_b`) into compile-time `const` `[u8; 128 * 128]` arrays.
- [ ] Replace `Vec<Seed>` with fixed `[Seed; 64]` + `count: usize` storage.
- [ ] Consolidate `tick`, `speed`, `paused`, and `lights_on` inside `WaterSim`, exposing `sim.advance() -> bool` (`dirty`) and `sim.render(&mut Canvas<'_>)`.
- [ ] Derive `VariantArray` / `FromRepr` on `Palette` via `strum`.
- [ ] Add host unit tests for seed bounds clamping, ripple decay, and paused impulse stepping.

### Phase 4: Layout-Driven `HUD` (`src/hud/`)
- **Goal:** Eliminate hardcoded column ranges (`50..=59`) and remove `uefi::system` dependencies from `hud`.
- [ ] Refactor `hud.rs`, `cursor.rs`, `help.rs`, and `swatch.rs` to draw via `&mut Canvas<'_>`.
- [ ] Represent top-bar pills and palette swatches as measured `Rect` items so `render()` and `hit_test(ScreenPos)` share one geometry source of truth.
- [ ] Pass `platform_banner: &str` into `HudState` instead of calling `uefi::system` inside `hud`.
- [ ] Add host unit tests verifying HUD hit-testing across `640x480`, `1920x1080`, and `3840x2160`.

### Phase 5: `uefi/` Hardware Hardening & `main.rs` Slim-Down
- **Goal:** Remove global atomic state, replace `.unwrap()` calls with typed errors, and slim `main.rs` down to clean orchestration.
- [ ] Move `TABLET_STATE: AtomicU64` out of module scope into a `Pin<Box<AtomicU64>>` owned by `UsbTablet` and passed via `async_interrupt_transfer`'s `context` pointer.
- [ ] Use `bytemuck` POD structs in `uefi/nvram.rs` (`PreferredResolution`, `InvertScroll`) and zero-copy `bytemuck::cast_slice_mut` in `uefi/display.rs` (`&mut [BltPixel]` → `&mut [Pixel]`).
- [ ] Have `FrameClock::metrics(cap)` return a `FrameMetrics` snapshot directly to `HudState`.
- [ ] Simplify `main.rs` (`App`) to: poll `uefi` inputs → update `Pointer` / `Action` → step `WaterSim` → render `WaterSim` + `Hud` to `Canvas` → `Display::present()`.

---

## 5. Future Extensions (Post-`r1`)

- **`usb-mouse` support:** Implement `uefi/mouse.rs` polling UEFI `SimplePointer` or `UsbIo` boot-protocol mouse endpoints and feeding `PointerEvent::Relative` into `Pointer`.
- **WASM target:** Add a thin `wasm` crate/bin depending on `hackweek-2026-efi` (`lib`), mapping DOM pointer/keyboard events into `PointerEvent` + `Action` and blitting `Canvas` (`RGBA`) onto an HTML5 `<canvas>`.
- **Workspace split (`r2`):** Once `r1` ergonomics settle, promote `geom`/`gfx`/`hud`, `water`, and `uefi` into standalone workspace crates if reuse across other projects warrants it.
