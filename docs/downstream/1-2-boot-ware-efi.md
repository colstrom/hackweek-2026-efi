# boot-ware-efi

A bare-metal (`#![no_std]`, `#![no_main]`) rapid-fire micro-game gauntlet written in Rust that gates your operating system behind 5-second reflex challenges inside **UEFI firmware**.

## Concept

Instead of a static GRUB menu or password prompt, booting your machine drops you into a high-energy, 60 FPS micro-game marathon. Each round flashes a 1-to-2-word command (`DODGE!`, `MASH!`, `STOP AT 0!`, `CATCH!`) with a shrinking fuse bar at the bottom of the screen. Beat 3 micro-games to unlock the "real" boot target; lose your 3 lives and the firmware dramatically reboots or drops you into a mock recovery screen.

## Key Features

- **Trait-Based Micro-Game Roster (`MicroGame`):** Self-contained, zero-allocation mini-games sharing a unified `Canvas` and normalized input state (`ActionPressed`, `PointerPos`, `Axis`):
  - *Asteroid Dodge:* Steer a 16x16 ship with `usb-tablet` or arrow keys through falling debris.
  - *Reactor Mash:* Rapidly tap `Space` or `LMB` to fill a containment gauge before meltdown.
  - *Laser Stop:* Hit `Space` when a sweeping reticle aligns with a target zone.
  - *Packet Catch:* Move a basket to catch falling IPv6 packets while avoiding corrupted frames.
- **Hardware Cycle-Counter Fuse Timer:** Uses calibrated `CNTVCT_EL0` (`aarch64`) / `RDTSC` (`x86_64`) to drive sub-millisecond countdown fuses and escalating tempo multipliers (`1.0x` -> `1.5x`).
- **NVRAM High-Score & Streak Leaderboard:** Persists top Endless Mode streaks and fastest clear times across reboots in UEFI NVRAM.
- **Screen-Transition Effects:** Pure software-rendered wipe transitions (venetian blinds, pixelate-out, flash frames) between micro-games.

## Design & Architecture Notes

- **Fixed-Timestep Simulation:** Decouple simulation ticks (`60 Hz` deterministic step) from GOP `BltOp::BufferToVideo` presentation so micro-game physics behave identically on `aarch64` HVF and `x86_64` TCG.
- **Unified Input Abstraction:** Map keyboard keys (`Space`, `WASD`, Arrows) and `usb-tablet` coordinates into a single frame-snapshot `GameInput` struct so every micro-game supports both mouse and keyboard effortlessly.
- **Procedural Chiptune Audio (Optional Stretch):** On `x86_64` QEMU (`-audiodev` / PC speaker port `0x61`), emit victory/failure square-wave jingles via I/O port writes.

## Acceptance Criteria

- [ ] Boots straight into a title splash with `[1] BOOT CHALLENGE (3 LIVES)` and `[2] ENDLESS ARCADE` selectable via keyboard or `usb-tablet`.
- [ ] At least 4 distinct micro-games rotate randomly without repeating back-to-back, each completing within 4–5 seconds.
- [ ] Shrinking fuse bar smoothly counts down at 60 FPS and accurately triggers win/loss evaluation at `t = 0`.
- [ ] Endless Mode persists the highest streak to NVRAM and survives QEMU restarts.
- [ ] Passing the 3-game Boot Challenge displays an `"ACCESS GRANTED"` screen and cleanly executes the configured exit action.
