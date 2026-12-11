# Other Downstream Project Ideas (`fb-ui` + `efi-shell`)

A good downstream project breaks a *different* assumption than an emulator—otherwise it just tests the same loop twice.

## 1. Logic analyzer / bus-capture viewer (from ESP)

Load a capture file from `/CAPTURES`, zoom and pan across digital channels, drop two cursors, and read delta time.

- **Stress-tests:** `SimpleFileSystem` reads of larger files, `UsbTablet` drag/scroll ergonomics, horizontal clipping in `Canvas`, and `StackBuf` number formatting.
- **Why it fits:** No audio, no held-key twitchiness, and crisp pixel-aligned waveforms look great over `gop.blt()`.

## 2. Font, glyph, and palette lab

Edit `fb-ui`'s own `8x8` bitmap font, test shadow/contrast readability, inspect `BGRX` color ramps, and save presets to `NvramStore`.

- **Stress-tests:** Whether `fb-ui` really decoupled `UiScale`, text metrics, and palette assumptions—plus typed `NvramStore` versioning when a struct layout changes.
- **Bonus:** Pays back into every future tool built on the library.

## 3. Pre-boot hardware & GOP probe

Inspect `GraphicsOutput` modes, pixel formats (`BltOnly` vs framebuffer), `pixels_per_scan_line` padding, `FrameClock` drift, and pointer/keyboard behavior, then write a plain report back to the ESP.

- **Stress-tests:** Real-firmware edge cases that QEMU + AAVMF hides, plus the *write* path of `SimpleFileSystem` (where `fat:rw:` quirks stop being theoretical).
- **Why it's worth doing:** One boot on a spare machine catches more `efi-shell` lies than ten refactors.

## 4. Falling-sand / cellular automata sandbox

Discrete cell rules (`sand`, `wall`, `fire`, `emitter`) on a coarse grid integer-scaled into `Canvas`, painted with `UsbTablet`.

- **Stress-tests:** Partial-rect dirty blits (not just full-screen), pointer-to-grid coordinate inversion when letterboxed, and sustained frame pacing under uneven simulation cost.
- **Contrast with SG-1000:** Emulators have fixed timing and discrete buttons; cellular automata have bursty CPU cost and continuous pointer strokes.

## 5. Forth or tiny bytecode REPL

A tiny `no_std` stack VM with a text console, word history, and a small scratch framebuffer words can draw into.

- **Stress-tests:** `SimpleTextInput` edge cases (Shift, Backspace, arrows, dead keys, paste-like bursts), scrolling text in `fb-ui`, and clean separation between line editing and `efi-shell`.
- **Why it's useful:** Once it boots, you can test `fb-ui` drawing primitives interactively without a recompile-boot cycle.

## Picking the next one

- SG-1000 tests **fixed cadence + held input**.
- Pick **#3 (GOP/hardware probe)** if you care about real machines.
- Pick **#1 (capture viewer)** to push `fb-ui` layout, scrolling, and pointer precision.
- Skip full file managers or mini-OS shells—they pull `efi-shell` back toward the generic-framework trap.
