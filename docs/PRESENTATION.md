# Hack Week 2026 EFI — Presentation Notes & Demo Script

## Presentation Talking Points

### 1. The Hook: "What Happens Before the OS Boots?"
- **Zero OS, Zero Drivers, Zero GPU Acceleration:** This isn't a window inside macOS or Linux—it's a `#![no_std]`, `#![no_main]` PE/COFF EFI application (`BOOTAA64.EFI` / `BOOTX64.EFI`) running directly inside UEFI firmware before any kernel loads.
- **Cross-Architecture by Design:** The exact same Rust codebase compiles cleanly for both `aarch64-unknown-uefi` (running at 240+ FPS on Apple Silicon via HVF) and `x86_64-unknown-uefi` (under OVMF).

### 2. Interesting Engineering Challenges Solved
- **Custom Async USB HID Tablet Driver (`UsbIoProtocol`):**
  - UEFI's built-in `SimplePointer` protocol only supports relative mice (which fight QEMU's window capture), and opening `UsbIo` blindly steals the USB keyboard from `SimpleTextInput`.
  - **Solution:** Probe USB interfaces for the HID boot-less tablet (`class 0x03 / subclass 0x00 / protocol 0x00`), register an `async_interrupt_transfer` callback with `XhciDxe`, and pack `(x, y, buttons, wheel)` into a lock-free `AtomicU64` mailbox.
- **Compile-Time RFC-9562 UUIDv8 NVRAM Persistence:**
  - Instead of hardcoding a random GUID for UEFI Runtime Variables, a `const fn` FNV-1a hash derives a deterministic UUIDv8 namespace from `CARGO_PKG_NAME` at compile time—persisting screen resolution (`[ / ]`), scroll polarity (`I`), and a `0s` boot timeout in `NON_VOLATILE` firmware flash.
- **Sub-Microsecond Cycle-Counter Frame Pacing:**
  - EDK2's `BootServices::stall()` rounds to ~10ms timer ticks, which throttled a fixed 16ms sleep down to ~35 FPS.
  - **Solution:** Read `CNTVCT_EL0` / `CNTFRQ_EL0` on `aarch64` (and calibrate `RDTSC` over a 10ms stall on `x86_64`) to measure true CPU render time (`~1.8–5.4 ms`) and sleep only the remaining frame budget.
- **Two Distinct Software Shaders (`#![no_std]`, Zero Floats):**
  - **Dynamic Voronoi Caustics:** Fixed-point virtual `800`-wide coordinate space with adaptive block stepping (`2x2` to `4x4`) so resizing from `640x480` up to `4K` keeps consistent visual density and smooth framerates.
  - **Dual Sliding-Web Pixel-Art Mode (`M`):** Bakes two `128x128` toroidal Voronoi edge masks (`32 KB`) at startup, scrolls them in opposing directions with a fixed-point sine wobble LUT, and quantizes intersections into 3 pixel-art bands with sparkle glints and UV ripple refraction.

---

## Live Demo Script (3–4 Minutes)

1. **Boot & First Impression (`just run-aarch64`):**
   - Point out that QEMU skips the firmware splash immediately (thanks to the NVRAM `Timeout = 0` variable) and lands straight in bare-metal graphics at `60/60 FPS`.
   - Point to the bottom-left telemetry bar (`AARCH64 | UEFI 2.70 (EDK II) | 1280x720`) and move the cursor across the screen to show the hover wake parting the water cells.
2. **Interactive Physics & Tools (`LMB:GRAB` -> `LMB:DROP` -> `LMB:BOAT`):**
   - **Grab & Fling (`LMB:GRAB`):** Grab a caustic cell with the pixel-art hand cursor, drag it across the screen, and flick it.
   - **Shockwaves & Paused Sculpting (`RMB` + `Space`):** Right-click to fire a radial shockwave + expanding circular ripple. Hit `Space` to pause, sculpt the frozen caustics with the cursor, and right-click while paused to watch shockwave impulses ripple out and settle cleanly. Hit `Space` to resume.
   - **Seed Drop (`G` -> `LMB:DROP`):** Toggle to `LMB:DROP` (arrow cursor) and click to drop new seeds, or scroll the wheel to scale from `4` up to `64` seeds.
   - **Sailboat (`G` -> `LMB:BOAT`):** Toggle to `LMB:BOAT`—point out the pixel-art sailboat physically bobbing on the local wave height beneath it and leaving trailing wake ripples as you sail across the screen.
3. **Pixel-Art Shader & Palettes (`M` + Bottom-Right Swatches):**
   - Press `M` to switch to the **Dual Sliding-Web Pixel-Art Mode**—sail the boat or right-click to watch ripples bend the sliding pixel-art webs.
   - Click the bottom-right color swatches (`Ocean`, `Lava`, `Emerald`, `Monochrome`) and point out the zero-allocation custom bitmap HUD.
4. **Performance Flex (`F` + `[ / ]`):**
   - Click `60/60FPS` on the top bar (or press `F`) to step up to `120`, `240`, and `MAXFPS`—showing 240+ FPS in bare-metal software rendering (and press `]` to bump up to `2560x1440` at 100+ FPS, noting that the chosen resolution persists across reboots in UEFI NVRAM).
5. **The Finale Easter Egg (`LIGHTS:ON`):**
   - Click `[?]` in the top-right corner briefly to show the help modal (dismiss with `Esc`).
   - Click `LIGHTS:ON` once to dim to night-pool mode—then rapidly flip it 6 times (or right-click `LIGHTS`) to trigger **Strong Bad's *"THE SYSTEM IS DOWN"* Light Switch Rave**.
   - Press `Q` to cleanly power down the VM via `RuntimeServices::reset(ResetType::SHUTDOWN)`.
