# Implementation Roadmap & Verification

## Phase 1: Core Data Model & Host-Testable Story Engine
- Initialize Cargo project configured for `x86_64-unknown-uefi` (with `lib` target testable on host via `cargo test --lib --target <host-triple>`).
- Implement `StoryState` (`SurfaceBiosState`, `ContainmentState`, `MetaMemory`) in `src/state.rs` with `#[repr(C)]` layout assertions.
- Define `const` declarative schema (`TabDef`, `MenuNode`, `Condition`, `Effect`) in `src/lib.rs`.
- Write host unit tests verifying:
  - Reachability of Stage 1 -> Stage 2 breakout triggers (`Seamless` and `Hijack`).
  - Unlocking of `[THE BASEMENT]` and all narrative endings.
  - Three-tier reset semantics (`Standard F9`, `Containment F9`, `True Factory Wipe`).

## Phase 2: Stage 1 Native HII Prototype (`stage1_hii/`)
- Implement `ifr_builder.rs` to generate binary `EFI_HII_PACKAGE_STRINGS` and `EFI_HII_PACKAGE_FORMS` packages (`FORM_SET`, `VARSTORE`, `FORM`, `CHECKBOX`, `ONE_OF`, `ACTION`, `SUPPRESS_IF`).
- Implement `EFI_HII_CONFIG_ACCESS_PROTOCOL` (`ExtractConfig`, `RouteConfig`, `Callback`) on a custom driver handle.
- Verify in QEMU + OVMF that toggling a trigger item updates `StoryState`, reveals a `SUPPRESS_IF` diagnostic option, and cleanly exits `FormBrowser2::SendForm()` via `BrowserActionRequest::EXIT`.

## Phase 3: Stage 2 Dual-Backend Renderer (`stage2_tui/`)
- Implement `ScreenBackend` trait and `80×25` `Cell` grid buffer.
- Implement `GopVgaBackend` with embedded 8×16 IBM CP437 font and dirty-rect blitting.
- Implement `TextOutBackend` fallback for `-nographic` / text-only consoles.
- Build `layout.rs` (AMI/Award split-pane tabs, item list, right-hand help pane, footer legend) and input polling (`SimpleTextInput` + optional `SimplePointer` mouse hit-testing).

## Phase 4: Transitions, Glitches & NVRAM Persistence
- Implement `TransitionMode::Seamless` and `TransitionMode::Hijack` (screen flash, modal scolding, PC speaker beep helper).
- Implement `glitch.rs` (palette interpolation, character cell decay, ghost help text, GOP scanline tearing).
- Wire `nvram.rs` to `F10` ("Save & Exit Setup" + `ResetType::WARM`) and `F9` ("Load Setup Defaults" with layered reset logic).
- Verify NVRAM persistence across warm reboots in QEMU using persistent `OVMF_VARS.fd`.

## QEMU / OVMF Development Setup

```bash
# Build UEFI binary
cargo build --target x86_64-unknown-uefi

# Run host-side narrative graph tests
cargo test --lib --target x86_64-unknown-linux-gnu

# Boot in QEMU with writable OVMF_VARS.fd (for NVRAM F10 persistence testing)
qemu-system-x86_64 \
  -drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE.fd \
  -drive if=pflash,format=raw,file=./OVMF_VARS.fd \
  -drive format=raw,file=fat:rw:esp/ \
  -device usb-ehci -device usb-tablet \
  -audiodev pa,id=snd0 -machine pcspk-audiodev=snd0
```
