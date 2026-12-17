# mmu-pinball-efi

A bare-metal (`#![no_std]`, `#![no_main]`) physics pinball and spatial obstacle game written in Rust where walls and bumpers are enforced by **real hardware MMU page permissions (`EFI_MEMORY_ATTRIBUTE_PROTOCOL`)**—turning CPU Data Aborts and Page Faults into elastic physics collisions inside **UEFI firmware**.

## Concept & Vibes

Normally, a page fault on a read-protected (`RP`) page is an instant kernel panic or segmentation fault. `mmu-pinball-efi` turns a 1 MB contiguous block of page-aligned physical RAM into a 2D pinball table where every `64x64` pixel grid cell maps to a real `4 KB` hardware memory page. Open table space has `READ` permissions enabled; bumpers, walls, and flippers are marked `EFI_MEMORY_RP` (Read-Protected) in the CPU's live translation tables. To step the ball, the physics engine literally dereferences the byte at `(ball_x, ball_y)` in that arena—if the page is readable, the ball coasts freely; if it hits a bumper, the hardware MMU fires a real synchronous page-fault exception, which catches the faulting virtual address (`FAR_EL1` / `CR2`), reflects the ball's velocity, scores points, and lights up the bumper on GOP!

### Design Rules & Anti-Goals
- **Real MMU collisions:** No bounding-box `if/else` wall checks for table geometry—the CPU's page-table walker is the collision engine.
- **Anti-goals:** Not a full rigid-body 2D physics engine; keep ball kinematics crisp, arcade-fast, and deterministic.

## Key Features

- **Live Page-Table Table Sculptor:** Allocates 256 contiguous 4 KB pages (`1 MB` via `BootServices::allocate_pages`) and toggles `EFI_MEMORY_RP` attributes dynamically via `EFI_MEMORY_ATTRIBUTE_PROTOCOL::set_memory_attributes` as flippers move and targets toggle.
- **Hardware Page-Fault Reflection Handler:** Hooks synchronous Data Abort (`aarch64`) / Page Fault (`x86_64`) exceptions via `EFI_DEBUG_SUPPORT_PROTOCOL` (or native vector table), reads the exact faulting address (`FAR_EL1` / `CR2`), temporarily clears `RP` or advances `ELR_EL1`/`RIP` past the load instruction, and pushes a bounce impulse onto a lock-free atomic queue.
- **60 FPS GOP Pinball Table & Flippers:** Interactive flippers (`Z` / `/` or `usb-tablet` left/right clicks), glowing bumper rings that pulse on hardware fault interrupts, and a live MMU Fault Counter in the HUD.
- **NVRAM High-Score Table:** Persists top pinball scores and total hardware page faults survived across reboots in UEFI NVRAM.

## Design & Architecture Notes

- **QEMU Hardware & Flags (`edk2-stable202608`):** Works out of the box with standard `just run-aarch64` (`-M virt -accel hvf`) and `just run-x86_64` (`-M q35`). As of `edk2-stable202502`+, `EFI_MEMORY_ATTRIBUTE_PROTOCOL` (`set_memory_attributes` / `clear_memory_attributes`) is wired natively into `ArmVirtQemu`, so toggling `EFI_MEMORY_RP` on 4 KB arena pages works through the standard UEFI protocol without manual `TTBR0_EL1` descriptor edits.
- **Firmware Traps & Edge Cases:**
  - Always restore normal `READ | WRITE` attributes (`clear_memory_attributes(..., EFI_MEMORY_RP)`) on all 256 pages before exiting (`[Q]` / `Esc`) so UEFI's `FreePages` pool allocator never touches a read-protected page during cleanup.
  - Keep the faulting memory-read probe inside a single isolated `#[inline(never)]` function with a known load instruction so the exception handler can advance `ELR_EL1` (`+4` bytes on `aarch64`) cleanly.
- **Upstream Shell Pressure-Test (`fb-ui` / `efi-shell`):** Exercises `fb-ui` circle/ring drawing primitives, `StackBuf` telemetry counters, and `efi-shell` low-latency keyboard/tablet flipper inputs.

## Acceptance Criteria

- [ ] Allocates a 1 MB page-aligned arena and successfully toggles `EFI_MEMORY_RP` permissions on individual 4 KB pages via `EFI_MEMORY_ATTRIBUTE_PROTOCOL`.
- [ ] Reading from a protected bumper page triggers a caught hardware page fault that bounces the ball and increments the HUD fault counter without crashing firmware.
- [ ] Left and right flippers respond smoothly to keyboard and `usb-tablet` inputs at 60 FPS, dynamically updating page permissions as they swing.
- [ ] Cleanly restores all page attributes and frees memory on exit (`[Q]`), persisting high scores to UEFI NVRAM.
- [ ] Pinball kinematics, table layouts, and software fallback collision tests pass `cargo test --lib` with `#![deny(unsafe_code)]`.
