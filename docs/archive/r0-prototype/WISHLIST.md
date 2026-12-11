# Remaining Ideas & Roadmap (Sorted by Estimated Effort)

## 1. Cross-Architecture Smoke Test (`just run-x86_64`)
- **Effort:** Trivial (~5 mins, 0–1 commit)
- **Scope:** Run `just run-x86_64` to verify `RDTSC` frequency calibration (`src/device/clock.rs`), `OVMF_VARS.fd` NVRAM persistence, `usb-tablet` interrupt polling, and GOP modes under `qemu-system-x86_64`.

## 2. Responsive Paused Interaction (`App::poll_pointer` / `App::run`)
- **Effort:** Tiny (~10 mins, 1 commit)
- **Scope:** Allow active right-click shockwave velocity impulses to advance and damp down even while `paused` (`Space`), so shockwave splashes visibly settle instead of waiting until unpaused.

## 3. Clickable Top Banner Controls (`RUN/PAUSED`, `FPS` Cap)
- **Effort:** Small (~15–20 mins, 1 commit)
- **Scope:** Mirror `src/hud/swatch.rs` by adding hit-test regions on the top HUD banner (e.g., clicking `RUN`/`PAUSED` emits `Action::TogglePause`, clicking `FPS` emits `Action::CycleFrameCap`) so the entire demo can be driven via pointer alone.

## 4. Expanding Click Ripples (`src/voronoi_water/ripple.rs`)
- **Effort:** Small–Medium (~25–35 mins, 2 commits)
- **Scope:**
  - **Commit 1:** Add `Ripple { x, y, radius, strength }` with a fixed-capacity `[Option<Ripple>; 8]` ring buffer and `step()` decay in `src/voronoi_water/ripple.rs`.
  - **Commit 2:** Spawn a ripple on left/right click and radially warp `(disp_x, disp_y)` + add a wavefront `foam` crest inside `VoronoiWater::sample()`.

## 5. Seed Grabbing & Flinging (`src/voronoi_water/seed.rs` & `PointerState`)
- **Effort:** Medium (~30–40 mins, 2 commits)
- **Scope:**
  - **Commit 1:** Track cursor virtual delta `(dvx, dvy)` in `PointerState` (`src/device/tablet/pointer_state.rs`).
  - **Commit 2:** Store `grabbed_seed: Option<usize>` on `VoronoiWater`—locking onto the nearest seed within hit radius while `left_down` is held (when not clicking a HUD swatch), dragging it directly, and imparting `(dvx, dvy)` fling velocity on release.

## 6. Floating Buoy / Wave-Bobbing Cursor (`src/hud/cursor.rs`)
- **Effort:** Medium (~30–40 mins, 1–2 commits)
- **Scope:** Sample the local wave height beneath `(pointer.vx, pointer.vy)` and offset the rendered cursor `py` by `±1–2` scaled pixels (or swap to a buoy pixel-art sprite) so the cursor visibly floats on the water surface.

## 7. Dual Sliding-Web Pixel-Art Mode (`[M]` Toggle — `src/voronoi_water/web.rs`)
- **Effort:** Medium–Large (~45–60 mins, 3 commits)
- **Scope:**
  - **Commit 1:** Bake two wrapping `128×128` toroidal Voronoi edge masks (`32 KB`) at startup from ~14 random seeds each (`src/voronoi_water/web.rs`).
  - **Commit 2:** Add a fixed-point sine LUT wobble, two-direction scrolling intersection (`web_a` & `web_b`), 2-band quantized pixel-art shading, and UV ripple refraction.
  - **Commit 3:** Add `Action::ToggleRenderMode` (`M` key) and display the active shader mode (`CAUSTICS` vs. `PIXEL WEB`) in the top HUD banner.

## 8. Stretch Architecture / Firmware Experiments (Multi-Commit)
- **Effort:** Large (Half-day to multi-day each)
  1. **Spatial Grid / Jump Flooding Algorithm (JFA):** Partition seeds into a coarse virtual grid (e.g., `16×10` buckets) in `#![no_std]` so `sample()` only checks neighboring cells, scaling smoothly to `500+` seeds at native 4K.
  2. **Bootloader Chainloader Buoys (`SimpleFileSystem`):** Scan the ESP for `.efi` bootloaders (`\EFI\...\*.efi`), render labeled floating buoys on the water, and chainload via `boot::load_image` + `boot::start_image` when clicked.
  3. **Multi-Core Rendering (`MpServices`):** Split `VoronoiWater::render` into horizontal bands across AP cores via `uefi::proto::pi::mp::MpServices`.
  4. **Bare-Metal Audio (`pcspk`):** Modulate QEMU PC speaker timer frequency (`0x42`/`0x61` port I/O on `x86_64`) from wave/shockwave energy.
