# bios-zork-efi

A bare-metal (`#![no_std]`, `#![no_main]`) psychological horror and surrealist text adventure written in Rust that disguises itself as a **1998–2008 corporate AMI/Award BIOS Setup Utility**—complete with HII/TUI tabs, voltage monitors, and fake PCI device trees that slowly unravel into an interactive dungeon.

## Concept

Everyone expects a BIOS setup screen to be rigid, boring, and purely informational. `bios-zork-efi` recreates the iconic blue-and-grey split-pane BIOS aesthetic—either by driving UEFI's native `EFI_HII_DATABASE_PROTOCOL` / `SimpleTextOutput` box-drawing modes or rendering a pixel-perfect VGA bitmap replica on GOP. As you navigate through `Main`, `Advanced`, `Chipset`, and `Boot`, the hardware values begin subtly lying to you (`CPU Temp: 37.0°C (Warm to the touch)`, `IRQ 13: Haunted`), unlocking hidden submenus, inventory items, and branching narrative choices.

## Key Features

- **Authentic Retro BIOS TUI Engine:** Classic two-column layout (interactive settings tree on the left, context-sensitive "Item Specific Help" panel on the right, and a bottom legend bar `[↑↓] Select [Enter] Submenu [F10] Save & Exit`).
- **Stateful Narrative Flag Graph (`lib.rs`):** A zero-allocation story engine where toggling seemingly mundane BIOS flags (`"Enable Legacy Floppy"`, `"Overclock Northbridge"`, `"Disable Halt On Error"`) mutates world state, unlocks new tabs (`[THE BASEMENT]`), and alters item descriptions.
- **Dual-Mode Renderer:** Supports both high-DPI GOP pixel-art VGA font rendering (`8x16` IBM CP437 glyphs) and optional native `EFI_HII_DATABASE_PROTOCOL` form/string package registration for pure firmware authenticity.
- **NVRAM "Save & Exit Setup" Persistence:** Pressing `F10` actually writes your story progress, inventory flags, and discovered endings into UEFI NVRAM (`NON_VOLATILE`), so rebooting resumes your descent—or remembers past playthroughs (`"Welcome back. You already tried disabling ACPI last time."`).

## Design & Architecture Notes

- **Declarative Menu & Story Schema:** Define menus, selectable options, and conditional visibility predicates as `const` data structures in `lib.rs` so the entire narrative graph is compile-time verified and requires zero heap allocation.
- **Subtle Visual Glitch Effects:** When "sanity" or "bus stability" drops, apply deterministic character-cell corruption, palette shifts (classic BSOD blue -> phosphor amber -> blood red), and fake POST beep timings.
- **Mouse + Keyboard Parity:** Support classic arrow-key/Enter navigation alongside `usb-tablet` click selection on tabs and menu rows.

## Acceptance Criteria

- [ ] Launches into an authentic-looking blue/grey BIOS setup screen with working top tabs, item help sidebar, and keyboard navigation.
- [ ] Toggling specific hardware settings dynamically reveals hidden submenus and progresses a multi-ending interactive fiction storyline.
- [ ] Pressing `F10` ("Save & Exit Setup") persists story flags to UEFI NVRAM and triggers a warm reboot (`ResetType::WARM`), which acknowledges the prior save on boot.
- [ ] Includes a "Load Setup Defaults (`F9`)" option that cleanly resets NVRAM story state to start a fresh run.
- [ ] Story graph reachability and state transitions are verified by host unit tests (`cargo test --lib`).

