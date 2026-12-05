// src/hud/cursor.rs

use uefi::proto::console::gop::BltPixel;

use crate::app::tool::PointerTool;

const CURSOR_W: usize = 16;
const CURSOR_H: usize = 16;

/// 16x16 classic arrow cursor stored as `(outline_bits, fill_bits)` MSB-first (`0x8000` = x=0).
const ARROW_ROWS: [(u16, u16); CURSOR_H] = [
    (0x8000, 0x0000),
    (0xC000, 0x0000),
    (0xA000, 0x4000),
    (0x9000, 0x6000),
    (0x8800, 0x7000),
    (0x8400, 0x7800),
    (0x8200, 0x7C00),
    (0x8100, 0x7E00),
    (0x8080, 0x7F00),
    (0x8040, 0x7F80),
    (0x87C0, 0x7800),
    (0x9200, 0x6C00),
    (0xA200, 0x4C00),
    (0xC100, 0x0600),
    (0x0100, 0x0600),
    (0x00C0, 0x0000),
];

/// 16x16 open hand cursor for `PointerTool::Grab` when idle.
const OPEN_HAND_ROWS: [(u16, u16); CURSOR_H] = [
    (0x0600, 0x0000),
    (0x1980, 0x0600),
    (0x2660, 0x1980),
    (0x2690, 0x1960),
    (0x2690, 0x1960),
    (0x2690, 0x1960),
    (0x6690, 0x1960),
    (0x9010, 0x6FE0),
    (0x9010, 0x6FE0),
    (0x8810, 0x77E0),
    (0x4010, 0x3FE0),
    (0x4020, 0x3FC0),
    (0x2020, 0x1FC0),
    (0x1040, 0x0F80),
    (0x0840, 0x0780),
    (0x0780, 0x0000),
];

/// 16x16 closed grabbing hand cursor for `PointerTool::Grab` while dragging.
const CLOSED_HAND_ROWS: [(u16, u16); CURSOR_H] = [
    (0x0000, 0x0000),
    (0x0000, 0x0000),
    (0x0000, 0x0000),
    (0x0000, 0x0000),
    (0x1EE0, 0x0000),
    (0x2910, 0x16E0),
    (0x4910, 0x36E0),
    (0x4010, 0x3FE0),
    (0x8010, 0x7FE0),
    (0x8010, 0x7FE0),
    (0x4010, 0x3FE0),
    (0x4020, 0x3FC0),
    (0x2020, 0x1FC0),
    (0x1040, 0x0F80),
    (0x0840, 0x0780),
    (0x0780, 0x0000),
];

/// 16x16 sailboat sprite (`sail_bits`, `hull_bits`) with dark outline computed from their union.
const BOAT_ROWS: [(u16, u16); CURSOR_H] = [
    (0x0100, 0x0000),
    (0x0300, 0x0000),
    (0x0740, 0x0000),
    (0x0FC0, 0x0000),
    (0x1FC0, 0x0000),
    (0x3FC0, 0x0000),
    (0x7FC0, 0x0000),
    (0xFFC0, 0x0000),
    (0xFFC0, 0x0000),
    (0x0100, 0x0000),
    (0x0000, 0x7FFE),
    (0x0000, 0x3FFC),
    (0x0000, 0x1FF8),
    (0x0000, 0x0FF0),
    (0x0000, 0x0000),
    (0x0000, 0x0000),
];

fn put_scaled_pixel(backbuffer: &mut [BltPixel], width: usize, height: usize, px: usize, py: usize, cx: usize, cy: usize, color: BltPixel) {
    let scale = super::ui_scale(width);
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

fn draw_sprite(
    backbuffer: &mut [BltPixel],
    width: usize,
    height: usize,
    px: usize,
    py: usize,
    rows: &[(u16, u16); CURSOR_H],
    fill: BltPixel,
    outline: BltPixel,
) {
    for (cy, &(out_bits, fill_bits)) in rows.iter().enumerate() {
        for cx in 0..CURSOR_W {
            let bit = 1u16 << (CURSOR_W - 1 - cx);
            let color = if (out_bits & bit) != 0 {
                outline
            } else if (fill_bits & bit) != 0 {
                fill
            } else {
                continue;
            };
            put_scaled_pixel(backbuffer, width, height, px, py, cx, cy, color);
        }
    }
}

fn draw_boat(backbuffer: &mut [BltPixel], width: usize, height: usize, px: usize, py: usize, wave_height: i32) {
    let scale = super::ui_scale(width);
    let bob = ((wave_height - 32) / 16) * scale as i32;
    let draw_y = (py as i32 + bob).clamp(0, height.saturating_sub(1) as i32) as usize;

    let sail = BltPixel::new(248, 252, 255);
    let hull = BltPixel::new(195, 115, 55);
    let outline = BltPixel::new(10, 16, 26);

    for (cy, &(sail_bits, hull_bits)) in BOAT_ROWS.iter().enumerate() {
        let filled = sail_bits | hull_bits;
        let ring = (filled << 1) | (filled >> 1);
        for cx in 0..CURSOR_W {
            let bit = 1u16 << (CURSOR_W - 1 - cx);
            let color = if (sail_bits & bit) != 0 {
                sail
            } else if (hull_bits & bit) != 0 {
                hull
            } else if (ring & bit) != 0 {
                outline
            } else {
                continue;
            };
            put_scaled_pixel(backbuffer, width, height, px, draw_y, cx, cy, color);
        }
    }
}

/// Render a resolution-scaled pointer sprite matching the active `PointerTool` and water wave height.
pub(crate) fn draw_cursor(
    backbuffer: &mut [BltPixel],
    width: usize,
    height: usize,
    px: usize,
    py: usize,
    tool: PointerTool,
    wave_height: i32,
    left_down: bool,
    right_down: bool,
) {
    if width == 0 || height == 0 {
        return;
    }

    if tool == PointerTool::Boat {
        draw_boat(backbuffer, width, height, px, py, wave_height);
        return;
    }

    let fill = if left_down {
        BltPixel::new(110, 245, 255)
    } else if right_down {
        BltPixel::new(255, 200, 75)
    } else {
        BltPixel::new(248, 252, 255)
    };
    let outline = BltPixel::new(10, 16, 26);

    let rows = match tool {
        PointerTool::Grab if left_down => &CLOSED_HAND_ROWS,
        PointerTool::Grab => &OPEN_HAND_ROWS,
        PointerTool::Drop | PointerTool::Boat => &ARROW_ROWS,
    };

    draw_sprite(backbuffer, width, height, px, py, rows, fill, outline);
}
