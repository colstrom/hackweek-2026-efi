# hackweek-2026-efi

A bare-metal (`#![no_std]`, `#![no_main]`) interactive Voronoi water caustics visualizer written in Rust that runs directly inside **UEFI firmware**—before an operating system ever boots—on both `aarch64` and `x86_64`.

Inspired by [this short on how *Valdrin* renders pixel-art water](https://youtube.com/watch?v=lF_oc6Tq0iU) using Voronoi edge patterns.

## Highlights

- **Pre-OS Bare-Metal Graphics:** Uses UEFI Graphics Output Protocol (`GOP`) with dynamic mode switching (`640x480` up to `4K`) and two switchable software shaders (`[M]`): adaptive block-stepped Voronoi caustics and a dual toroidal sliding-web pixel-art mode with sparkle glints.
- **WASM-Ready Type-Driven Core (`lib.rs`):** All simulation physics, HUD layout/rendering, pointer state machines, and input command routing live in a zero-allocation `#![no_std]` core library (`Session`) with compile-time domain invariants (`NonZeroUsize` `ScreenSize`, `UiScale`, `bitflags` `Buttons`, and `bounded-integer` ranges), leaving platform adapters (`src/main.rs` for UEFI, or a future `wasm32` host) as thin I/O shells.
- **Interrupt-Driven USB HID Tablet Input:** Discovers and claims QEMU's `usb-tablet` via `UsbIoProtocol::async_interrupt_transfer` backed by lock-free `AtomicU64` mailboxes, coexisting cleanly with `SimpleTextInput` (`usb-kbd`).
- **Interactive Fluid Physics & Pointer Tools:** Hover wakes, expanding circular click ripples, radial shockwaves, and three distinct pointer tools (`LMB:GRAB` hand sprite for dragging/flinging cells, `LMB:DROP` arrow for spawning seeds, and `LMB:BOAT` wave-bobbing sailboat that leaves trailing wakes)—including responsive shockwave/ripple impulses while paused.
- **UEFI NVRAM Persistence:** Deterministically derives an RFC-9562 UUIDv8 vendor GUID from the crate name at compile time to persist preferred screen resolution and scroll polarity across reboots in `NON_VOLATILE` runtime variables.
- **Hardware Cycle-Counter Frame Pacing:** Calibrates `CNTVCT_EL0` (`aarch64`) / `RDTSC` (`x86_64`) to measure exact per-frame CPU render time and pace frames across `30 / 60 / 120 / 240 FPS` or uncapped modes.
- **Interactive Zero-Allocation HUD:** Custom drop-shadow bitmap typography, single-source-of-truth clickable top-bar status badges (`FPS`, `ACTIVE/PAUSED`, `LIGHTS`, `LMB:GRAB/DROP/BOAT`, `[?]`), bottom-right palette swatches, and a centered `[?]` shortcut overlay.

## Controls

### Pointer (`usb-tablet`)

| Input | Action |
| :--- | :--- |
| **Move** | Part nearby water cells with a gentle wake (also sculpts static caustics while **paused**, and trails wake ripples in `LMB:BOAT` mode) |
| **Left-Click** | Grab/drag/fling a cell (`LMB:GRAB`), spawn a seed + ripple (`LMB:DROP`), or splash a ripple (`LMB:BOAT`); also clicks HUD badges and bottom-right palette swatches |
| **Right-Click** | Trigger a radial shockwave + expanding wavefront ripple |
| **Middle-Click** | Reset the simulation (requires a 3-button mouse) |
| **Scroll Wheel** | Increase or decrease the active seed count (`4..=64`) |

### Keyboard (`usb-kbd`)

| Key | Action |
| :--- | :--- |
| `Space` | Pause / resume simulation |
| `M` | Toggle between Voronoi caustics and dual sliding-web pixel-art mode |
| `G` | Cycle left-click pointer tool (`LMB:GRAB` -> `LMB:DROP` -> `LMB:BOAT`) |
| `P` or `1`–`4` | Cycle or select color palette (`Ocean`, `Lava`, `Emerald`, `Monochrome`) |
| `L` | Toggle ambient lighting on/off |
| `,` / `.` (`<` / `>`) | Decrease / increase seed count by 4 |
| `-` / `+` (`=`) | Decrease / increase wave animation speed (`0..=8`) |
| `[` / `]` | Cycle GOP display resolution (persisted to NVRAM) |
| `F` | Cycle frame rate cap (`30`, `60`, `120`, `240`, `Uncapped`) |
| `I` | Invert scroll-wheel polarity (persisted to NVRAM) |
| `?` or `/` | Toggle the centered controls & shortcuts help overlay (`Esc` dismisses when open) |
| `H` | Toggle HUD visibility |
| `R` | Reset seeds, speed, lights, and pause state |
| `Q` or `Esc` | Cleanly shut down the VM via UEFI Runtime Services |

## Prerequisites & Running (QEMU)

Install external dependencies via Homebrew (`brew bundle`) and ensure `rustup` is installed (`rust-toolchain.toml` automatically provisions the `aarch64-unknown-uefi` and `x86_64-unknown-uefi` targets):

```sh
# Install QEMU (with EDK2 firmware), just, and yq
brew bundle

# Build and boot on ARM64 (Apple Silicon HVF accelerated)
just run-aarch64

# Build and boot on x86_64
just run-x86_64

# Reset persisted NVRAM variables (resolution, scroll polarity, boot timeout)
just reset-nvram-aarch64
just reset-nvram-x86_64
```

## Architecture

```text
src/
├── lib.rs                  # Platform-agnostic, zero-allocation #![no_std] core (host-testable, WASM-ready)
│   ├── geom.rs             # Non-empty ScreenSize, ScreenPos, VirtualPos, Rect, aspect-ratio Viewport
│   ├── gfx.rs              # BGRX Pixel (bytemuck Pod), discrete UiScale, Canvas<'a>, glyph & rect blitters
│   ├── hud/                # Single-source-of-truth TopBarLayout, help modal, palette swatches & cursors
│   ├── input/              # Domain-scoped InputCommand (Sim/Ui/Host), LightSwitch, bitflags Buttons & TabletAxis
│   ├── session.rs          # Self-contained Session state machine (input routing, tick & render)
│   ├── stack_buf.rs        # Zero-heap core::fmt::Write buffer for HUD status lines
│   └── water/              # Zero-alloc Voronoi caustics shader, const-baked pixel web, WaveHeight/SeedCount/WaveSpeed
├── main.rs                 # Thin UEFI entry point, NVRAM boot timeout setup, App loop & VM shutdown
└── uefi/                   # Thin UEFI hardware and protocol adapters
    ├── clock.rs            # Architectural cycle-counter calibration & frame-rate pacer
    ├── display.rs          # GOP mode discovery/switching, NVRAM restore/save, blt present
    ├── guid.rs             # Compile-time RFC-9562 UUIDv8 vendor GUID derivation
    ├── keyboard.rs         # SimpleTextInput polling -> InputCommand mapping
    ├── nvram.rs            # UEFI runtime variable persistence (resolution & scroll polarity)
    └── tablet.rs           # UsbIo async interrupt transfer & pinned AtomicU64 mailbox
```
