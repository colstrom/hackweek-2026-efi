# tty-wolf-efi

A bare-metal (`#![no_std]`, `#![no_main]`) 3D Wolfenstein-style raycaster and falling-sand sandbox written in Rust that targets **only `EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL`**—rendering smooth 60 FPS sub-cell graphics using Unicode half-blocks (`▀`), box-drawing glyphs, and 16-color terminal attributes that work identically in a GOP text console *and* over a headless QEMU `-nographic` serial terminal.

## Concept

Before GOP graphics even initialize—or on headless servers with no GPU at all—UEFI provides `EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL`, a character-cell console supporting cursor positioning, 16 foreground colors, 8 background colors, and Unicode box/block characters. By packing two vertical pixels into every single character cell using the Upper Half Block (`U+2580` `'▀'`) with independent foreground (top pixel) and background (bottom pixel) colors, `tty-wolf-efi` turns a standard `80x25` or `160x50` UEFI text console into a `160x100` pseudo-pixel display.

## Key Features

- **Double-Vertical-Resolution Half-Block Blitter (`lib.rs`):** Converts a `W x (2*H)` indexed 16-color framebuffer into minimal ANSI/UEFI cell runs, diffing against the previous frame's cell grid so only changed character cells are transmitted over `SimpleTextOutput`.
- **Two Switchable Text-Mode Engines (`[M]`):**
  - *3D Raycast Maze:* Textured-feel DDA raycaster with distance-shaded walls (`█`, `▓`, `▒`, `░`), floor/ceiling gradients, and `WASD` movement.
  - *Noita-Lite Falling Sand:* Cellular automata sandbox (`Sand`, `Water`, `Stone`, `Fire`) where you move a text cursor to pour elements and watch physics play out in crisp Unicode blocks.
- **Zero-GOP Headless Compatibility:** Runs over `-nographic` serial stdio in macOS Terminal / iTerm2 as well as QEMU's graphical UEFI console (`conout` splitter).
- **Cycle-Counter Frame Pacing & Diff Telemetry:** Displays live FPS, dirty-cell count per frame, and UART byte throughput in the top text row.

## Design & Architecture Notes

- **Dirty-Cell Run Batching:** Because `SimpleTextOutput::output_string` takes null-terminated `UCS-2` (`&CStr16`) slices, batch horizontally adjacent cells that share identical `(fg, bg)` attributes into a single `StackBuf16` string write—cutting UEFI protocol call overhead by 10x–20x.
- **UEFI Color Palette Constraints:** UEFI `SimpleTextOutput` supports 16 foreground colors (`0..=15`) but only 8 background colors (`0..=7`, non-bright). Design the half-block encoder in `lib.rs` to automatically swap `'▀'` vs `'▄'` (Lower Half Block) whenever the top pixel requires a bright (`8..=15`) color!
- **QEMU Flags:** Works with both your standard `just run-aarch64` setup and a headless `just run-headless` target passing `-nographic`.

## Acceptance Criteria

- [ ] Queries `SimpleTextOutput::current_mode` to adapt dynamically to `80x25`, `100x31`, or max available UEFI text console dimensions.
- [ ] Renders a playable 3D DDA raycast maze at >= 30 FPS using `'▀'`/`'▄'` half-block color pairing without flickering.
- [ ] Toggling to Falling Sand mode (`[M]`) runs real-time cellular automata physics with interactive cursor pouring.
- [ ] Dirty-cell diffing reduces idle-frame `SimpleTextOutput` calls to zero when the scene is static.
- [ ] Half-block color-pair solver (handling bright-FG / dark-BG swapping) and raycaster math pass `cargo test --lib` with zero `unsafe` blocks.


