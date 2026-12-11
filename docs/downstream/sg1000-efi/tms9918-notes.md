# TMS9918 VDP Notes

SG-1000 uses a TMS9918A-family VDP: `256x192` active picture, `16 KB` VRAM, `16` fixed colors.

## Registers (`R0..=R7`)

| Reg | Key bits | Meaning |
| --- | --- | --- |
| `R0` | bit 1 (`M3`) | Mode select bit (enables Graphics II with `R1` bits `M1`/`M2`) |
| `R1` | bit 6 (`BLANK`), bit 5 (`IE`), bit 4 (`M1`), bit 3 (`M2`), bit 1 (`SIZE`), bit 0 (`MAG`) | Display enable, frame IRQ enable, mode bits, `16x16` sprites, `2x` sprite zoom |
| `R2` | bits `3..=0` | Name table base: `(r2 & 0x0F) << 10` |
| `R3` | bits `7..=0` | Color table base (mask differs in Graphics II) |
| `R4` | bits `2..=0` | Pattern table base (mask differs in Graphics II) |
| `R5` | bits `6..=0` | Sprite attribute table base: `(r5 & 0x7F) << 7` |
| `R6` | bits `2..=0` | Sprite pattern table base: `(r6 & 0x07) << 11` |
| `R7` | bits `7..=4` text fg, bits `3..=0` backdrop | Backdrop color index (`0` behaves as backdrop/transparent) |

## Mode decoding

| `M3` (`R0.1`) | `M2` (`R1.3`) | `M1` (`R1.4`) | Mode | Priority |
| --- | --- | --- | --- | --- |
| `0` | `0` | `0` | Graphics I | Implement first |
| `1` | `0` | `0` | Graphics II | Implement first (most games) |
| `0` | `1` | `0` | Multicolor | Defer until a game needs it |
| `0` | `0` | `1` | Text | Defer until a game needs it |

In Graphics II, `R3` and `R4` act as masks as well as base selectors (`r3 & 0x80` selects the `0x0000`/`0x2000` half; `r4 & 0x04` selects the `0x0000`/`0x2000` half). Check a test ROM early—this is the most common garbled-tile bug.

## Sprites

- Sprite attribute table holds up to 32 entries of 4 bytes: `(y, x, pattern, color_and_ec)`.
- `y == 0xD0` stops sprite processing for the rest of the table.
- Stored `y` is offset by `+1` on screen (`y == 0xFF` starts at scanline `0`).
- If bit 7 (`EC`, early clock) of byte 3 is set, subtract `32` from `x`.
- Color index `0` is transparent.
- Cap visible sprites at 4 per scanline; set status bit 6 (`5S`) and low 5 bits to the 5th sprite index when exceeded.
- Set status bit 5 (`C`) when two opaque sprite pixels overlap.

## Status byte (`0xBF` read)

| Bit | Meaning |
| --- | --- |
| `7` | Frame interrupt flag (`F`) |
| `6` | Fifth-sprite flag (`5S`) |
| `5` | Sprite collision (`C`) |
| `4..=0` | Fifth-sprite number |

## Palette (`Pixel::rgb(r, g, b)`)

Color `0` is transparent in patterns/sprites and falls through to the `R7` backdrop color.

```rust
pub const TMS9918_PALETTE: [Pixel; 16] = [
    Pixel::rgb(0x00, 0x00, 0x00), // 0: Transparent (renders as backdrop)
    Pixel::rgb(0x00, 0x00, 0x00), // 1: Black
    Pixel::rgb(0x21, 0xC8, 0x42), // 2: Medium Green
    Pixel::rgb(0x5E, 0xDC, 0x78), // 3: Light Green
    Pixel::rgb(0x54, 0x55, 0xED), // 4: Dark Blue
    Pixel::rgb(0x7D, 0x76, 0xFC), // 5: Light Blue
    Pixel::rgb(0xD4, 0x52, 0x4D), // 6: Dark Red
    Pixel::rgb(0x42, 0xEB, 0xF5), // 7: Cyan
    Pixel::rgb(0xFC, 0x55, 0x54), // 8: Medium Red
    Pixel::rgb(0xFF, 0x79, 0x78), // 9: Light Red
    Pixel::rgb(0xD4, 0xC1, 0x54), // 10: Dark Yellow
    Pixel::rgb(0xE6, 0xCE, 0x80), // 11: Light Yellow
    Pixel::rgb(0x21, 0xB0, 0x3B), // 12: Dark Green
    Pixel::rgb(0xC9, 0x5B, 0xBA), // 13: Magenta
    Pixel::rgb(0xCC, 0xCC, 0xCC), // 14: Gray
    Pixel::rgb(0xFF, 0xFF, 0xFF), // 15: White
];
```

## Deliberate non-goals

- Mid-scanline register or VRAM tricks
- Undocumented hybrid VDP modes
- NTSC composite artifacting or CRT filters
