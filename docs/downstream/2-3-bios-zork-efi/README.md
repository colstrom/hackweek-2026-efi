# `bios-zork-efi`

A bare-metal (`#![no_std]`, `#![no_main]`) psychological horror and surrealist text adventure written in Rust that disguises itself as a **1998–2008 corporate AMI/Award BIOS Setup Utility**.

## Concept & Two-Stage Architecture

Rather than immediately rendering a custom TUI, `bios-zork-efi` turns UEFI's own Human Interface Infrastructure (HII) constraints into a narrative mechanic through a **Two-Stage Execution Model**:

1. **Stage 1 — The Facade (`EFI_FORM_BROWSER2_PROTOCOL`):**
   - Boots into a genuine firmware-rendered UEFI setup utility backed by `EFI_HII_DATABASE_PROTOCOL`, `EFI_HII_CONFIG_ACCESS_PROTOCOL`, and compiled IFR form/string packages.
   - Hardware readouts and item help descriptions begin subtly lying (`CPU Temp: 37.0°C (Warm to the touch)`, `IRQ 13: Haunted`), using native `EFI_IFR_SUPPRESS_IF` expressions to reveal unsettling options.
   - Crossing a narrative tipping point triggers `BrowserActionRequest::EXIT` inside `ConfigAccess::Callback()`, cleanly exiting `SendForm()` into Stage 2.
2. **Stage 2 — The Unraveling (GOP CP437 / `SimpleTextOutput`):**
   - Takes over rendering via a unified cell-grid engine—defaulting to **GOP (`GraphicsOutput`) with an 8×16 IBM CP437 bitmap font** for authentic 1998 VGA visuals and pixel-level glitches, with automatic fallback to **`SimpleTextOutput`** on text-only or serial consoles.
   - Features context-driven transitions (**Seamless** disguise vs. **Hijack** crash/scolding), palette shifts (BSOD blue → phosphor amber → blood red), hidden tabs (`[THE BASEMENT]`), and three-tier NVRAM persistence (`F10` Save & Reboot / `F9` Layered Reset).

## Documentation Index

- [`ARCHITECTURE.md`](./ARCHITECTURE.md) — Crate layout, boot lifecycle, `StoryState` three-tier persistence model, and host-testable narrative schema.
- [`STAGE1_HII.md`](./STAGE1_HII.md) — Native UEFI HII package structure, IFR opcode design, `ConfigAccess` callbacks, and the `SendForm()` breakout mechanism.
- [`STAGE2_RENDERER.md`](./STAGE2_RENDERER.md) — Split-pane AMI/Award TUI layout, GOP 8×16 CP437 vs. `SimpleTextOutput` backends, transition modes, and glitch pipeline.
- [`ROADMAP.md`](./ROADMAP.md) — Phased implementation milestones, QEMU/OVMF test setup, and acceptance criteria.
