# Stage 2 Design: Custom TUI / GOP Breakout Renderer

Once Stage 1 exits `FormBrowser2`, `stage2_tui` takes direct control of screen rendering, input polling, and visual degradation.

## 1. Dual Rendering Architecture (`backend/`)

All UI layout and glitch passes write into an intermediate virtual grid of `Cell` structs (typically `80×25` character cells, scaled cleanly to the active display resolution):

```rust
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cell {
    pub glyph: u8,      // IBM CP437 character index (0x00..=0xFF)
    pub fg: RgbColor,
    pub bg: RgbColor,
}

pub trait ScreenBackend {
    fn dimensions(&self) -> (usize, usize);
    fn present(&mut self, cells: &[Cell], glitch_state: &GlitchParams);
}
```

### Primary Backend: `GopVgaBackend` (`gop_vga.rs`)
- **Selection:** Used automatically whenever `uefi::proto::console::gop::GraphicsOutput` is available on the console handle.
- **Font:** Embeds an authentic **8×16 IBM CP437 bitmap font** (`256 * 16 = 4,096 bytes` in `.rodata`), guaranteeing pixel-identical 1998–2008 AMI/Award box-drawing glyphs regardless of host firmware font quirks.
- **Rendering:** Scales the `80×25` cell grid (`640×400` logical pixels) centered or integer-scaled into the GOP framebuffer using a shadow backbuffer (diffing dirty cells so full-screen redraws remain fast without hardware acceleration).
- **Exclusive Capabilities:** Supports smooth 24-bit RGB palette interpolation, horizontal scanline tearing, sheared glyph rows, and static snow pixels.

### Fallback Backend: `TextOutBackend` (`text_out.rs`)
- **Selection:** Used automatically when GOP is unavailable (e.g., QEMU `-nographic` serial console or headless firmware).
- **Console Mode Note (`ArmVirtQemu` / `edk2-stable202608`):** On `aarch64` `ArmVirtQemu`, `SetupBrowserDxe` and `DisplayEngineDxe` initialize a default `SimpleTextOutput` mode of `100×31` (or larger) rather than classic `80×25`. Always query `SimpleTextOutput::current_mode()` (or explicitly select mode `0` if `80×25` is available) and center the `80×25` layout grid inside the active console dimensions so Seamless transitions from Stage 1 match cleanly.
- **Rendering:** Translates CP437 byte codes (`0xB3`, `0xC4`, `0xDA`, etc.) into Unicode box-drawing characters (`│`, `─`, `┌`) and quantizes `RgbColor` to the 16 standard `uefi::proto::console::text::Color` values.

## 2. AMI/Award Split-Pane Layout (`layout.rs`)

```text
┌──────────────────────────────────────────────────────────────────────────────┐
│                 AMIBIOS HIFLEX SETUP UTILITY - VERSION 1.54                  │
├──────────────────────────────────────────────────────────────────────────────┤
│  Main   Advanced   Chipset   Boot   [THE BASEMENT]                           │
├───────────────────────────────────────────────┬──────────────────────────────┤
│                                               │      Item Specific Help      │
│  System Time                [03:14:07]        │ ──────────────────────────── │
│  System Date                [10/31/1999]      │                              │
│                                               │ Do not adjust the system     │
│  ► Legacy Diskette A        [1.44M, 3.5 in.]  │ clock while the bus is       │
│    IRQ 13 Routing           [Haunted]         │ listening.                   │
│    Onboard Audio            [Bleeding]        │                              │
│                                               │                              │
├───────────────────────────────────────────────┴──────────────────────────────┤
│  ↑↓:Select Item   ←→:Select Screen   Enter:Select   F9:Defaults   F10:Save   │
└──────────────────────────────────────────────────────────────────────────────┘
```

- **Top Tab Bar:** Renders standard tabs (`Main`, `Advanced`, `Chipset`, `Boot`) plus conditional horror tabs (`[THE BASEMENT]`, `[IRQ 13]`, `[CMOS GRAVEYARD]`) unlocked via `StoryState` predicates.
- **Left Pane (~65% width):** Navigable settings tree showing option labels and live bracketed values (`[Enabled]`, `[37.0°C]`).
- **Right Pane (~35% width):** Context-sensitive `"Item Specific Help"` sidebar that updates dynamically—and can rewrite its own text mid-read when `sanity` is low.
- **Bottom Legend:** Displays key bindings (`[F9] Defaults`, `[F10] Save & Exit`).

## 3. Transition Sequences (`transition.rs`)

When Stage 2 starts, `transition.rs` inspects `state.containment.transition_mode`:

1. **`TransitionMode::Seamless`:**
   - Immediately draws the classic blue/grey (`#0000AA` / `#AAAAAA`) AMI BIOS split-pane screen on frame 0 with no splash or delay.
   - The player initially believes they are still inside the firmware's native setup utility until subtle anomalies accumulate.
2. **`TransitionMode::Hijack`:**
   - Triggered on escape rejections (e.g., attempting a fake reset while contained) or deep horror triggers.
   - Executes a timed sequence using `boot::stall()`:
     1. Rapidly inverts screen palette (`#0000AA` → `#FFFFFF` → `#880000` blood red) with random CP437 noise cells.
     2. Plays discordant legacy PC speaker beeps (ports `0x61` / `0x42` on `x86_64`, no-op if unavailable).
     3. Displays a centered modal (`CMOS CHECKSUM BAD — OVERRIDE DENIED / YOU CANNOT UNPLUG WHAT IS ALREADY IN NVRAM`) before dropping into the corrupted Stage 2 setup screen.

## 4. Deterministic Glitch Pipeline (`glitch.rs`)

Glitch effects are driven deterministically from `sanity`, `bus_stability`, and a frame/tick PRNG seed (`XorShift32`):

- **Palette Shifts:** Interpolates background/border colors from BSOD Blue (`#0000AA`) → Phosphor Amber (`#AA5500`) → Blood Red (`#770000`) as `bus_stability` degrades.
- **Cell Corruption:** Randomly swaps non-focused background characters with CP437 block/symbol glyphs (`░`, `▒`, `▓`, `§`, `Φ`) at a probability inversely proportional to `sanity`.
- **Ghost Text Injection:** Temporarily overwrites lines in the right-hand `"Item Specific Help"` pane with second-person whispers before snapping back when the cursor moves.
- **GOP-Only Scanline Tear:** Shifts horizontal pixel rows by `±2..8px` on affected scanlines during low `bus_stability`.
