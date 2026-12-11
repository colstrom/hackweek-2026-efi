# Next Steps Plan (`r1.1` Hardening, `i686` UEFI, `usb-mouse`, & WASM)

## 1. Clear the New Lint Baseline (`just lint` & `just lint-intense`)

- [ ] **Migrate `#[allow(...)]` to `#[expect(..., reason = "...")]`:** Update `src/uefi/clock.rs`, `src/uefi/display.rs`, and `src/uefi/tablet.rs` to satisfy `allow_attributes` and `allow_attributes_without_reason`.
- [ ] **Fix `missing_debug_implementations` & `unused_qualifications`:** Add `#[derive(Debug)]` (or manual `fmt::Debug`) to public core types (`Canvas`, `WaterSim`, `HudState`, `StackBuf`) and remove redundant module paths.
- [ ] **Triage `just lint-intense`:** Promote eligible pure functions to `const fn` (`missing_const_for_fn`) and audit `indexing_slicing` / `arithmetic_side_effects` in `src/lib.rs`, adding targeted `#[expect(..., reason = "...")]` where bounds are invariant.

---

## 2. Add `i686-unknown-uefi` Target & QEMU Support

- [ ] **`rust-toolchain.toml`:** Add `"i686-unknown-uefi"` alongside `"aarch64-unknown-uefi"` and `"x86_64-unknown-uefi"`.
- [ ] **`.cargo/config.toml`:** Add `[target.i686-unknown-uefi]` and `intense-i686` Clippy alias.
- [ ] **`src/uefi/clock.rs`:** Enable `core::arch::x86::_rdtsc()` on `#[cfg(target_arch = "x86")]` so 32-bit x86 uses the hardware TSC instead of falling back to `0`.
- [ ] **`justfile`:** Add `install-i686`, `run-i686` (`qemu-system-i386` with EDK2 32-bit OVMF firmware), `reset-nvram-i686`, and include `i686-unknown-uefi` in `just check` and `just lint`.

---

## 3. Add Relative USB Mouse Support (`src/uefi/mouse.rs`)

- [ ] **HID Boot-Protocol Mouse Driver (`src/uefi/mouse.rs`):** Discover USB HID boot-protocol mice (`interface_class == 0x03`, `interface_subclass == 0x01`, `interface_protocol == 0x02`) via `UsbIo` interrupt transfers, emitting `PointerEvent::Relative { dx, dy, buttons, wheel }`.
- [ ] **Multi-Device Pointer Polling (`src/main.rs`):** Poll both `UsbTablet` (`Absolute`) and `UsbMouse` (`Relative`) in `App::poll_pointer()`, feeding both into the unified `Pointer` state machine.

---

## 4. Expand Host Unit Test Coverage (`just test`)

- [ ] **Shader Rendering Smoke Tests (`src/water.rs`):** Render both `ShaderMode::Caustics` and `ShaderMode::PixelWeb` into a small `Canvas` (`160x120`) and assert non-zero pixel output and `set_lights(false)` dimming.
- [ ] **Multi-Resolution HUD Hit-Testing (`src/hud.rs`):** Verify `hit_test_top_banner` and `hit_test_swatch` across `640x480` (`scale = 2`), `1920x1080` (`scale = 3`), and `3840x2160` (`scale = 4`).
- [ ] **Tool Cycling & Buffer Edge Cases (`src/input/tool.rs`, `src/stack_buf.rs`):** Verify `PointerTool::next()` full-cycle wrap-around and `StackBuf` capacity truncation without panic.

---

## 5. WASM Target Harness (Pre-`r2` Architecture Validation)

- [ ] **Channel Layout Abstraction (`src/gfx.rs`):** Add a Cargo feature (e.g., `rgba` vs default `bgrx`) so `Pixel` memory layout matches HTML5 `<canvas>` `ImageData` (`RGBA`) with zero conversion cost while preserving `BGRX` for UEFI GOP.
- [ ] **Minimal `wasm32-unknown-unknown` Harness:** Build a thin browser entrypoint (`wasm-bindgen` / `web-sys` or raw JS `WebAssembly.Memory` pixel buffer) driving `WaterSim`, `Pointer`, `hud::render`, and `requestAnimationFrame` on top of `src/lib.rs` to validate platform boundaries before any `r2` workspace split.
