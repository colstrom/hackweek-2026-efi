# nvram-pet-efi

A bare-metal (`#![no_std]`, `#![no_main]`) virtual pet written in Rust that lives entirely inside **UEFI NVRAM runtime variables**—evolving, getting hungry, and aging across cold boots based on the hardware Real-Time Clock (`RTC`).

## Concept

Most virtual pets run as background daemons or mobile apps. This one exists only in the fleeting window before an operating system loads. When you boot your machine, the firmware reads the pet's serialized state and last-seen timestamp from SPI flash (`NON_VOLATILE` NVRAM), computes how many real-world hours or days passed while the machine was powered off, and renders its current mood, hunger, and cleanliness directly to the GOP framebuffer.

## Key Features

- **RTC Offline Time-Delta Engine:** Queries `uefi::runtime::get_time()` on boot to compute elapsed wall-clock time since the last shutdown, decaying hunger, happiness, and hygiene (or triggering evolutionary milestones) while powered down.
- **Zero-Allocation `#![no_std]` Core (`lib.rs`):** Deterministic state machine (`PetState`, `LifeStage`, `Mood`) using `bounded-integer` stats (`0..=100`), fixed-point sprite blitting, and host-testable time-jump simulations.
- **Persistent NVRAM Storage:** Stores compact, checksummed (`CRC32`) binary save slots inside a custom RFC-9562 UUIDv8 vendor namespace (`RuntimeServices::set_variable`), with automatic fallback/recovery if flash variables are corrupted or cleared.
- **USB HID & Keyboard Care Actions:** Feed, wash, play a mini-game, discipline, or toggle the room lights via `SimpleTextInput` or `usb-tablet` clicks on pixel-art HUD icons.
- **Optional Chain-Boot Mode:** Can either shut down the VM (`ResetType::SHUTDOWN`) or chain-load `\EFI\BOOT\OS_BOOT.EFI` once the pet is fed and happy.

## Design & Architecture Notes

- **NVRAM Wear & Size Discipline:** Keep the serialized save struct under 64 bytes (`#[repr(C)]` + `bytemuck::Pod` + magic version header + checksum). Only flush to NVRAM on explicit user actions (feeding/cleaning) or clean exit—never every frame.
- **Sprite Sheet Baking:** Encode 16x16 and 32x32 4-color indexed pixel art sprites as `const` bitpacked arrays at compile time, mapped through dynamic palettes (`Day`, `Night`, `Sick`, `Ghost`).
- **QEMU Time-Travel Testing:** Add a `just` recipe passing `-rtc base=2026-12-20T12:00:00` to QEMU so you can test days of neglect or evolution without waiting.

## Acceptance Criteria

- [ ] Cold-booting QEMU with a fresh `OVMF_VARS.fd` / `AAVMF_VARS.fd` hatches a new egg and persists initial state to NVRAM.
- [ ] Rebooting after advancing QEMU's RTC clock by 6 hours visibly reduces hunger/happiness and changes the pet's idle animation.
- [ ] Leaving the pet unattended for 72+ simulated hours transitions it to the `Ghost` state with a reset (`[R]`) option to hatch a new generation.
- [ ] Interactive care buttons (Feed, Wash, Play, Lights) respond to both keyboard shortcuts and `usb-tablet` clicks with immediate visual feedback.
- [ ] Core simulation logic (`src/lib.rs`) passes `cargo test --lib` with zero `unsafe` blocks and zero heap allocations.
