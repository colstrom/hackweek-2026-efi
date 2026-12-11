# Active Roadmap & Remaining Backlog

> *Audited against the current `r2.1` codebase. All `r0`–`r2.1` milestones are implemented and archived under `docs/archive/`.*

---

## 1. Immediate Code Hygiene (1–2 Small Commits)
* **Make `UsbTablet::poll()` lossless (`src/uefi/tablet.rs`):** Replace `load` + `compare_exchange` with `self.mailbox.swap(0, Ordering::AcqRel)` so an xHCI IRQ firing between `load` and `compare_exchange` cannot be dropped.

---

## 2. Internal `r2.2` Structural Polish (From `r2` Retrospective)
Each item is scoped to a single focused commit keeping `just check`, `just test`, `just lint`, and `just lint-intense` at zero warnings:

* **Unify top-bar rendering & hit-testing (`src/hud/banner.rs` & `src/hud.rs`):** Have `TopBarLayout` format each status segment into `StackBuf<96>` while simultaneously recording badge `Rect`s and `InputCommand` bindings—eliminating the two-file co-change hotspot and preventing width drift.
* **Extract `WaterSim` into `src/water/sim.rs`:** Move `WaterSim`, `WaterImpulse`, `ShaderMode`, and `WaveSpeed` out of `src/water.rs` (~315 lines) into `src/water/sim.rs`, leaving `src/water.rs` as a concise module facade under the 250-line file guideline.

---

## 3. Platform Extensions & Optional Features
* **WASM Host Harness (`wasm32-unknown-unknown`):**
  * Add an `rgba` Cargo feature flag in `src/gfx.rs` so `Pixel` matches HTML5 `<canvas>` `ImageData` (`RGBA`) with zero swizzling while preserving `BGRX` for UEFI GOP.
  * Scaffold a thin browser entrypoint driving `Session`, `Canvas<'_>`, and `requestAnimationFrame` to validate platform boundaries prior to workspace extraction.
* **`i686-unknown-uefi` Target & QEMU Support:**
  * Add `"i686-unknown-uefi"` to `rust-toolchain.toml`, `.cargo/config.toml` (`intense-i686`), and `justfile` (`install-i686`, `run-i686`, `reset-nvram-i686`).
  * Enable `core::arch::x86::_rdtsc()` on `#[cfg(target_arch = "x86")]` in `src/uefi/clock.rs`.
* **Relative USB HID Boot Mouse (`src/uefi/mouse.rs`):**
  * Discover USB HID boot-protocol mice (`class 0x03`, `subclass 0x01`, `protocol 0x02`) via `UsbIo` interrupt transfers, emitting `PointerEvent::Relative` alongside `UsbTablet`.
* **Shader & Firmware Stretch Ideas:**
  * **Spatial Grid / JFA:** Partition Voronoi seeds into a coarse `#![no_std]` virtual grid (e.g., `16x10` cells) to scale to `500+` seeds at native 4K.
  * **Custom Cursor Hotspots & Multi-Boat Fleet:** Offset sprite rendering by true tool hotspots (fingertip, keel, arrow tip) and allow `PointerTool::Boat` to drop persistent drifting mini-boats.
  * **NVRAM Shader/Tool Persistence:** Persist `ShaderMode` and `PointerTool` alongside `PreferredResolution` and `InvertScroll`.
  * **ESP Chainloader Buoys (`SimpleFileSystem`):** Enumerate `.efi` binaries on the ESP as clickable floating buoys (`boot::load_image` + `boot::start_image`).
  * **Multi-Core Rendering (`MpServices`):** Distribute Voronoi scanline bands across Application Processors via `EFI_MP_SERVICES_PROTOCOL`.

---

## 4. Shared Library Extraction (`fb-ui` + `efi-shell`)
Following [methodology/playground.md](methodology/playground.md) (*"Discover Abstractions, Never Invent Them Early"*), extract reusable crates only when building the first downstream consumer (`sg1000-efi` or `backplane-efi`):

* **`fb-ui` (`#![no_std]`, zero `alloc`, `#![deny(unsafe_code)]`):** `geom`, `gfx` (`Pixel`, `UiScale`, `Canvas`), `stack_buf`, `input` (`Pointer`, `Buttons`, `LightSwitch`), and generic `hud` primitives (`glyph`, `draw_pill`, `draw_shadow_text`, integer aspect-fit blitting).
* **`efi-shell` (`#![no_std]`, `alloc`):** `Display`, `FrameClock` (with exact microsecond period pacing for `16,688 µs` NTSC), `guid::from_name`, app-parameterized `NvramStore`, `UsbTablet`, and opt-in `disable_watchdog()` / `disable_boot_timeout()`.
* **First Post-Extraction `fb-ui` Upgrades (Driven by Catalog Convergence):** Add `stride` + `Canvas::sub_canvas(Rect)` zero-alloc clipping, `measure_text`, full `0x20..=0x7E` ASCII glyphs, and a `LineEditor` / `LogRing` terminal widget once a second consumer (`debug-efi`, `backplane-efi`, or `acpi-xray-efi`) requires split-pane or text-console rendering.

See [downstream/upstream-shell-extraction.md](downstream/upstream-shell-extraction.md) for the full cross-catalog extraction blueprint.
