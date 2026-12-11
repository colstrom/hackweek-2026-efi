# Hack Week 2026 EFI — Interactive Water Plan

## Completed Today
- **Bare-Metal UEFI Voronoi Water Shader (`#![no_std]`):** Fixed-point virtual `800`-wide caustic renderer with adaptive block stepping (`2x2`–`4x4`), 4 palettes (`Ocean`, `Lava`, `Emerald`, `Monochrome`), runtime GOP resolution switching (`[` / `]`), and an 8x8 bitmap HUD.
- **Custom USB HID Tablet Driver (`src/tablet.rs`):** Async xHCI interrupt-IN polling (`UsbIoProtocol::async_interrupt_transfer` + `AtomicU64`) for QEMU's `usb-tablet` (`0x0627:0x0001`), keeping `Input` (`usb-kbd`) untouched and avoiding `XhciDxe` sync timeout errors.
- **Normalized Cursor Overlay (`src/hud.rs`):** 1:1 coordinate mapping from `0..=32767` into screen pixels `(px, py)` and virtual shader space `(vx, vy)` with a crisp outlined reticle that changes color on left/right click.

---

## Tomorrow's Plan (Touchpad-Friendly, No Scroll Wheel)

### Commit 3: Interactive Water Physics (`src/voronoi_water.rs` & `src/main.rs`)
- [ ] **Cursor Wake / Repulsor (Hover):**
  - When `pointer.visible`, gently push Voronoi seeds within ~`80` virtual units radially away from `(pointer.vx, pointer.vy)`.
  - Clamp burst velocity to `[-4, 4]` and gradually damp seeds back toward normal drift speed (`[-2, 2]`) so the water parts smoothly around the cursor and settles organically.
- [ ] **Left-Click Expanding Ripples (`pointer.left_clicked`):**
  - Maintain a fixed-capacity ring buffer (e.g. `8` slots) of `Ripple { x, y, radius, strength }` in virtual `800 x virtual_height` coordinates.
  - Advance `radius` and decay `strength` inside `VoronoiWater::step()`.
  - In `VoronoiWater::render()`, warp `disp_x`/`disp_y` radially and add a bright `foam` crest near each active ripple's wavefront.
- [ ] **Right-Click Seed Drop (`pointer.right_clicked`):**
  - Spawn a new Voronoi seed at `(pointer.vx, pointer.vy)` (up to `MAX_SEEDS = 64`) so right-clicking paints new caustic cells onto the water.
- [ ] **Responsive Paused Interaction:**
  - Allow left-click ripples and right-click seed drops to trigger and re-render (`dirty = true`) even when the simulation is paused (`Space`).

### Commit 4: Seed Grabbing/Flinging & Touchpad Polish
- [ ] **Seed Grabbing & Flinging:**
  - Clicking and holding `left_down` near an existing Voronoi seed locks onto it so you can drag the caustic cell around with the touchpad, and releasing flings it using your cursor delta velocity.
- [ ] **Floating Buoy / Glowing Drop Cursor:**
  - Upgrade the reticle into a bobbing pixel-art buoy / glowing water drop that bobs subtly with the wave height beneath it.
- [ ] **Clickable HUD Controls:**
  - Hit-test clicks on the top HUD banner (`PALETTE`, `SEEDS`, `RUN/PAUSED`) so the entire demo can be driven via touchpad alone.
- [ ] **Cross-Architecture Smoke Test:**
  - Verify `just run-x86_64` alongside `just run-aarch64` to confirm identical USB HID tablet polling and shader behavior on both architectures.

### Commit 5: Dual Sliding-Web Pixel-Art Mode (`[M]` Toggle)
- [ ] **Toroidal 128×128 Tileable Voronoi Webs:**
  - At startup, bake two `128×128` wrapping edge masks (`web_a` and `web_b`, `32 KB` total) from ~14 random dots each using wrap-around distance (`dx = dx.min(128 - dx)`), keeping only pixels where `d2 - d1` is near an edge.
- [ ] **Sliding Web Intersection:**
  - Scroll `web_a` and `web_b` in two different directions each frame (`(u + tick, v + tick / 2)` and `(u - tick / 2, v + tick)`) and multiply/AND them so caustics only light up where the two webs cross—running at native pixel-art resolution even in 4K GOP modes.
- [ ] **Two-Level Quantized Shading, Wobble & Glints:**
  - Snap caustic brightness into **2 crisp pixel-art bands** (base water, mid web, bright intersection crest) per palette.
  - Add a subtle fixed-point sine LUT wobble to `(u, v)` and sparse animated sparkle glints at peak intersections.
- [ ] **UV Refraction Ripples:**
  - Apply cursor wake and expanding click rings as local `(du, dv)` UV offsets before sampling `web_a` and `web_b` so mouse ripples physically bend the sliding caustic webs.

---

## Future / Stretch Hack-Week Ideas
- **Bootloader-as-a-Screensaver / Chainloader:** Enumerate other `.efi` binaries on the ESP (`SimpleFileSystem`) and render floating buoys on the water that chainload (`boot::load_image` + `boot::start_image`) an OS when clicked.
- **Multi-Core Rendering (`MP_SERVICES`):** Use UEFI's `MpServices` protocol to wake secondary CPU cores and render horizontal slices of the Voronoi frame in parallel.
- **Jump Flooding Algorithm (JFA) / Spatial Grid:** Replace the `O(pixels × seeds)` brute-force loop with JFA or spatial grid partitioning in `#![no_std]` to scale up to `500+` seeds at native 4K.
- **Bare-Metal Audio ("PC Speaker" Caustics):** Drive legacy PC speaker port I/O (or QEMU `pcspk`) to generate procedural ambient synth waves synced to `tick` and `speed`.
