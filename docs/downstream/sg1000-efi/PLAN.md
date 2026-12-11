# SG-1000 on UEFI: Extraction & Implementation Plan

> *Consolidated architecture, extraction checklist, and phased roadmap for `sg1000-efi` (companion to `../0-1-sg1000-efi.md`, `sg1000-memory-io.md`, `tms9918-notes.md`, `uefi-quirks.md`, and `adr/001-no-generic-efi-framework.md`).*

---

## 1. Crate Boundaries

Split `hackweek-2026-efi` into two narrow crates (`fb-ui` and `efi-shell`), keep the emulator split cleanly between a zero-`alloc` `sg1000-core` and a thin `sg1000-efi` shell, and let real pain—held keys, exact NTSC cadence, ROM loading—drive every extraction rather than building a generic UEFI app framework.

| Crate | `#![no_std]` / `alloc` | Owns | Explicitly excludes |
| :--- | :--- | :--- | :--- |
| **`fb-ui`** | `#![no_std]`, zero `alloc` | `ScreenSize`, `ScreenPos`, `Rect`, `Pixel` (`BGRX`), `UiScale`, `Canvas`, `StackBuf`, 8x8 glyph table, shadow text, pill/dim primitives, integer aspect-fit helper | `Viewport` (`VIRTUAL_WIDTH = 800`), `TOP_SEGMENTS`, water palettes, water cursors |
| **`efi-shell`** | `#![no_std]`, `alloc` | `Display`, `FrameClock`, `FrameCap` (microsecond pacing), `guid::from_name`, parameterized `NvramStore`, `UsbTablet`, `format_platform_banner`, `disable_watchdog()` | Key-to-command mapping, automatic `disable_boot_timeout()` side effects, app main loop |
| **`hackweek-2026-efi`** | App | `Viewport`, `water::*`, `Session`, `LightSwitch`, `PointerTool`, water HUD & keybindings | Reusable framebuffer & UEFI plumbing |
| **`sg1000-core`** | `#![no_std]`, zero `alloc` | Z80 wiring (`z80emu`), TMS9918 VDP, stubbed PSG, active-low controller state, `256x192` `BGRX` `Pixel` framebuffer | UEFI, `SimpleFileSystem`, NVRAM, host windowing |
| **`sg1000-efi`** | App | `/ROMS` discovery/loading, held-key & meta input mapping, integer blit into `Canvas`, debug HUD, NVRAM prefs | Console emulation logic |

### Key Invariants
* `fb-ui` and `sg1000-core` stay `#![no_std]` with zero `alloc` and `#![deny(unsafe_code)]`.
* `Pixel` is `BGRX` end-to-end (`sg1000-core` renders `[Pixel; 256 * 192]` directly so `sg1000-efi` never swizzles channels).
* Extraction happens only when a second consumer (`sg1000-efi`) needs a piece.

---

## 2. File-by-File Extraction Checklist (`hackweek-2026-efi` -> `fb-ui` + `efi-shell`)

| Current Path | Destination | Action |
| :--- | :--- | :--- |
| `src/gfx.rs` | `fb-ui` | Move `Pixel` (`BGRX`), `UiScale`, and `Canvas`; add `fit_integer(src_w, src_h, screen) -> (NonZeroUsize, Rect)` and row-duplicated nearest-neighbor scaled blit |
| `src/stack_buf.rs` | `fb-ui` | Move as-is; keep zero `alloc` |
| `src/hud/glyph.rs` | `fb-ui` | Move 8x8 glyph table and text drawing |
| `src/geom.rs` | Split | Move `ScreenSize`, `ScreenPos`, `Rect` to `fb-ui`; leave `Viewport` (`VIRTUAL_WIDTH = 800`) in `hackweek-2026-efi` |
| `src/hud/banner.rs` | Split | Move generic pill/dim/shadow helpers to `fb-ui`; move `format_platform_banner` to `efi-shell`; keep `TOP_SEGMENTS` in app |
| `src/uefi/display.rs` | `efi-shell` | Move `Display`; depend on `fb-ui::Pixel` directly |
| `src/uefi/clock.rs` | `efi-shell` | Move `FrameClock` and `FrameCap`; support exact microsecond period pacing (`16_688 µs` for NTSC SG-1000 at `~59.9227 Hz`) |
| `src/uefi/guid.rs` | `efi-shell` | Move compile-time UUIDv8 vendor GUID helper |
| `src/uefi/nvram.rs` | `efi-shell` | Move `NvramStore`; take app name at runtime (`NvramStore::for_app("sg1000-efi")`) instead of `env!("CARGO_PKG_NAME")`; keep `disable_boot_timeout()` opt-in |
| `src/uefi/tablet.rs` | `efi-shell` | Move `UsbTablet`; replace `poll()`'s `compare_exchange` with `swap(0, Ordering::AcqRel)` |
| `src/uefi/keyboard.rs` | Split | Keep protocol polling thin; leave app-specific key-to-command mapping in each binary |
| `src/water/**`, `Session`, `LightSwitch`, `PointerTool` | `hackweek-2026-efi` | Leave in water app |
| `justfile`, `.cargo/config.toml` | Copy/share | Reuse QEMU `aarch64` HVF / `x86_64` run targets and `intense` lint aliases |

---

## 3. Target Workspace Layout (`sg1000-efi`)

```text
sg1000-efi/
├── sg1000-core/          # #![no_std], zero alloc
│   ├── bus.rs            # Z80 Memory + Io impl (0xBE/0xBF VDP, 0x7E/0x7F PSG, 0xDC/0xDD pads)
│   ├── cart.rs           # Validated ROM slice (size bounds, optional RAM/mapper tag)
│   ├── pad.rs            # bitflags Pad1 / Pad2 -> active-low port bytes
│   ├── vdp.rs            # TMS9918 regs, 16 KB VRAM, Mode 1/2 + sprites, BGRX palette LUT
│   └── machine.rs        # Machine<'rom>: step_frame(&mut self, PadState) -> &[Pixel; 256 * 192]
├── sg1000-host/          # Optional disposable macOS dev/test harness
└── sg1000-efi/           # #![no_std], #![no_main], depends on fb-ui + efi-shell
    ├── main.rs           # Watchdog disable -> ROM picker -> fixed-cadence loop -> shutdown
    ├── input.rs          # USB HID boot-keyboard held keys + SimpleTextInput meta commands
    └── overlay.rs        # Optional Z80/VDP telemetry bar using fb-ui
```

### Dependencies
* `z80emu` (`default-features = false`) — Trait-driven `no_std` Z80 CPU core.
* `bitflags`, `bounded-integer`, `bytemuck`, `strum`, `thiserror` (all `default-features = false`, matching `hackweek-2026-efi`).

---

## 4. Phased Implementation Roadmap
1. **Prep & Workspace Split:** Switch `UsbTablet::poll()` to `swap(0, Ordering::AcqRel)`, and extract `fb-ui` and `efi-shell` while keeping `hackweek-2026-efi` green (`just lint`, `just test`, `just run-aarch64`).
2. **Prove `sg1000-core` on Host (`aarch64-apple-darwin`):** Wire `z80emu`, active-low `0xDC`/`0xDD` controller ports, stubbed `0x7E`/`0x7F` PSG, and `0xBF` VDP latch state transitions with `cargo nextest`.
3. **Implement TMS9918A Frame Renderer:** Backdrop color, Graphics I & II tile planes, and `8x8`/`16x16` sprites with `0xD0` termination, `5S` 5th-sprite flag, and `C` sprite collision flag.
4. **Boot `sg1000-efi` in QEMU:** Boot an embedded homebrew ROM at `5x` integer aspect-fit scaling (`1280x960` on `1920x1080`), exact `16,688 µs` frame pacing, and explicit `disable_watchdog()` on `aarch64` HVF and `x86_64`.
5. **Add `/ROMS` Picker (`SimpleFileSystem`) & NVRAM Preferences:** Enumerate `.sg` ROMs from `/ROMS` using `fb-ui` pills and `SimpleTextInput`, persisting GOP resolution in `NvramStore`.
6. **Add USB HID Boot-Keyboard Driver (`0x03/0x01/0x01`):** Implement held-key D-pad and button polling after games visibly run on screen.

---

## 5. Done Criteria
* `fb-ui` builds and passes unit tests on `aarch64-apple-darwin` with `#![no_std]`, zero `alloc`, and `#![deny(unsafe_code)]`.
* `efi-shell` builds for `aarch64-unknown-uefi` and `x86_64-unknown-uefi` with no water-specific terms (`TOP_SEGMENTS`, `BOAT`, `VIRTUAL_WIDTH`) and distinct `NvramStore` GUIDs per app.
* `hackweek-2026-efi` continues to pass `just lint`, `just lint-intense`, `just test`, and `just run-aarch64`.
