# melt-efi

A bare-metal (`#![no_std]`, `#![no_main]`) UEFI visual prank and pre-boot compositor written in Rust that captures the current GOP framebuffer (or a synthetic desktop capture), dissolves it with classic **1993 DOOM screen-melt** or 2D rigid-body physics, and then boots your OS.

## Concept

Firmware boot screens are notoriously sterile. `melt-efi` sits right in front of your real bootloader (or runs standalone in QEMU), grabs whatever pixels are currently on screen—or loads a pixel-perfect fake macOS/Linux desktop image from the EFI System Partition—and applies visceral, real-time physics destruction before handing control over to the OS.

## Key Features

- **Multiple Destruction Shaders (`[M]`):**
  - *DOOM Column Melt:* Randomized per-column vertical velocity offsets that drip down the screen to reveal an underlying "BIOS/Matrix" layer or black void.
  - *Gravity Tile Collapse:* Slices the screen into a grid of physical blocks that detach, collide, bounce, and pile up at the bottom of the monitor.
  - *CRT Power-Off Collapse:* Squeezes the framebuffer horizontally into a bright white scanline, then collapses vertically into a fading phosphor dot.
  - *Interactive Black Hole:* Spawns a gravitational singularity at your `usb-tablet` cursor that swirls and spaghettifies nearby screen pixels.
- **Live GOP Framebuffer Snapshot:** Reads the existing GOP video memory (`BltOp::VideoToBuffer`) on entry so any firmware logo or boot menu already on screen is seamlessly captured and destroyed.
- **Chain-Loading Support:** Optionally loads and starts a target `.efi` binary (`LoadImage` + `StartImage`) via UEFI Boot Services once the animation finishes.

## Design & Architecture Notes

- **Zero-Allocation Physics Grid:** For Gravity Tile Collapse, represent the screen as a fixed-size `[Tile; 1024]` array (`32x32` grid) with `16.16` fixed-point `(x, y, vx, vy)` state and simple floor/neighbor collision checks.
- **ESP Asset Fallback:** If the initial GOP framebuffer is pure black (common in headless/serial QEMU boots), generate a convincing procedural "fake desktop with terminal & error dialog" in `lib.rs` so the melt effect is immediately obvious.
- **Replay & Trigger Keys:** Pressing `Space` resets and replays the active destruction effect; pressing `Enter` immediately triggers the chain-boot handoff.

## Acceptance Criteria

- [ ] Captures the live GOP screen via `BltOp::VideoToBuffer` on entry (falling back to a procedural mock desktop if the screen is blank).
- [ ] Executes the DOOM column melt smoothly at 60 FPS across `640x480` up to `1920x1080` resolutions.
- [ ] Supports switching between at least 3 distinct destruction modes (`Column Melt`, `Gravity Tiles`, `CRT Collapse`) via keyboard or HUD pill.
- [ ] Clicking with `usb-tablet` in `Interactive` mode triggers localized pixel explosions or black-hole distortion at the cursor.
- [ ] Cleanly releases GOP exclusive handles before invoking `boot::load_image` / `boot::start_image` (or VM shutdown).
