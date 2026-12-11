# Hack Week 2026 EFI — Interactive Water Plan

## Completed (Days 1–2)
- **Bare-Metal UEFI Voronoi Water Shader (`#![no_std]`):** Fixed-point virtual `800`-wide caustic renderer (`src/voronoi_water/`) with adaptive block stepping (`2x2`–`4x4`), 4 palettes (`Ocean`, `Lava`, `Emerald`, `Monochrome`), runtime GOP resolution switching (`[` / `]`), and clean reset (`R` / middle-click).
- **Custom USB HID Tablet Driver (`src/device/tablet.rs`):** Async xHCI interrupt-IN polling (`UsbIoProtocol::async_interrupt_transfer` + `AtomicU64`) for QEMU's `usb-tablet` (`0x0627:0x0001`), keeping `Input` (`usb-kbd`) untouched and avoiding `XhciDxe` sync timeout errors.
- **Interactive Water Physics (`src/voronoi_water/`):**
  - **Cursor Wake / Repulsor (Hover):** Gently parts nearby Voronoi seeds within `64` virtual units of the cursor (also works while **paused**, letting you sculpt frozen caustics!).
  - **Left-Click Seed Drop:** Spawns new Voronoi seeds at `(pointer.vx, pointer.vy)` (up to `MAX_SEEDS = 64`, recycling the oldest when full).
  - **Right-Click Radial Shockwave:** Repels nearby seeds outward (`radius = 220`) with smooth velocity damping back toward cruising speed (`|v| <= 2`).
  - **Scroll-Wheel Seed Density:** Adjusts active seed count (`4..=64`) with NVRAM-persisted polarity inversion (`I`).
- **UEFI NVRAM Persistence (`src/nvram/`):** Deterministically derives an RFC-9562 UUIDv8 vendor GUID at compile time to persist preferred GOP resolution and scroll-wheel inversion across reboots.
- **Architectural Cycle-Counter Frame Pacing (`src/device/clock.rs`):** Calibrates `CNTVCT_EL0` (`aarch64`) / `RDTSC` (`x86_64`) for exact per-frame render telemetry (`FPS` + `ms/frame`) and configurable frame caps (`30 / 60 / 120 / 240 / Uncapped` via `F`).
- **High-Contrast HUD, Scaled Cursor & Clickable Swatches (`src/hud/`):** Drop-shadow bitmap typography, top status + bottom firmware telemetry banners, resolution-scaled arrow cursor, and clickable bottom-right palette swatches.
- **Clean Modular Architecture & Docs:** Layered `app` / `device` / `hud` / `nvram` / `voronoi_water` tree, `Brewfile`, `rust-toolchain.toml`, `README.md`, and `///` doc comments.

---

## Remaining / Optional Polish Before Presentation

### High-Impact Demo Checks
- [ ] **Cross-Architecture Smoke Test:** Run `just run-x86_64` alongside `just run-aarch64` to verify `RDTSC` calibration, USB HID tablet polling, and GOP modes on both architectures.
- [ ] **Expanding Click Ripples (Optional Visual Upgrade):** Add a fixed-capacity ring buffer of expanding circular wavefronts (`Ripple { x, y, radius, strength }`) on click that radially warp UV displacement and add a foam crest on top of the existing seed physics.
- [ ] **Seed Grabbing & Flinging (Optional):** Lock onto the nearest seed while `left_down` is held so you can drag caustic cells directly and fling them on release.

### Dual Sliding-Web Pixel-Art Mode (`[M]` Toggle — Optional)
- [ ] **Toroidal 128×128 Tileable Voronoi Webs:** Bake two `128×128` wrapping edge masks (`web_a` and `web_b`, `32 KB` total) from ~14 random dots each using wrap-around distance.
- [ ] **Sliding Web Intersection & Quantized Shading:** Scroll `web_a` and `web_b` in opposing directions with 2-band pixel-art shading, fixed-point wobble, and UV refraction ripples.

---

## Future / Stretch Hack-Week Ideas
- **Bootloader-as-a-Screensaver / Chainloader:** Enumerate other `.efi` binaries on the ESP (`SimpleFileSystem`) and render floating buoys on the water that chainload (`boot::load_image` + `boot::start_image`) an OS when clicked.
- **Multi-Core Rendering (`MP_SERVICES`):** Use UEFI's `MpServices` protocol to wake secondary CPU cores and render horizontal slices of the Voronoi frame in parallel.
- **Jump Flooding Algorithm (JFA) / Spatial Grid:** Replace the `O(pixels × seeds)` brute-force loop with JFA or spatial grid partitioning in `#![no_std]` to scale up to `500+` seeds at native 4K.
- **Bare-Metal Audio ("PC Speaker" Caustics):** Drive legacy PC speaker port I/O (or QEMU `pcspk`) to generate procedural ambient synth waves synced to `tick` and `speed`.
