// src/hud/cursor.rs

use uefi::proto::console::gop::BltPixel;

/// 12x16 classic arrow cursor stored as `(outline_bits, fill_bits)` MSB-first (`0x800` = x=0).
const CURSOR_W: usize = 12;
const CURSOR_H: usize = 16;
const CURSOR_ROWS: [(u16, u16); CURSOR_H] = [
    (0x800, 0x000),
    (0xC00, 0x000),
    (0xA00, 0x400),
    (0x900, 0x600),
    (0x880, 0x700),
    (0x840, 0x780),
    (0x820, 0x7C0),
    (0x810, 0x7E0),
    (0x808, 0x7F0),
    (0x804, 0x7F8),
    (0x87C, 0x780),
    (0x920, 0x6C0),
    (0xA20, 0x4C0),
    (0xC10, 0x060),
    (0x010, 0x060),
    (0x00C, 0x000),
];

/// Render a resolution-scaled arrow cursor whose fill color reflects active left/right button presses.
pub(crate) fn draw_cursor(
    backbuffer: &mut [BltPixel],
    width: usize,
    height: usize,
    px: usize,
    py: usize,
    left_down: bool,
    right_down: bool,
) {
    if width == 0 || height == 0 {
        return;
    }

    let scale = super::ui_scale(width);
    let fill = if left_down {
        BltPixel::new(110, 245, 255) // Electric cyan on left click
    } else if right_down {
        BltPixel::new(255, 200, 75) // Warm amber on right click
    } else {
        BltPixel::new(248, 252, 255) // Crisp ice-white idle arrow
    };
    let outline = BltPixel::new(10, 16, 26);

    for (cy, &(out_bits, fill_bits)) in CURSOR_ROWS.iter().enumerate() {
        for cx in 0..CURSOR_W {
            let bit = 1u16 << (CURSOR_W - 1 - cx);
            let color = if (out_bits & bit) != 0 {
                outline
            } else if (fill_bits & bit) != 0 {
                fill
            } else {
                continue;
            };

            for sy in 0..scale {
                let y = py + cy * scale + sy;
                if y >= height {
                    break;
                }
                let start = y * width + px + cx * scale;
                let end = (start + scale).min(y * width + width);
                if start < end {
                    backbuffer[start..end].fill(color);
                }
            }
        }
    }
}
