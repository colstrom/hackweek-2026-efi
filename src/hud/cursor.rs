// src/hud/cursor.rs

use crate::geom::Rect;
use crate::geom::ScreenPos;
use crate::gfx::Canvas;
use crate::gfx::Pixel;
use crate::input::PointerTool;
use crate::water::MID_WAVE_HEIGHT;
use crate::water::WaveHeight;

const CURSOR_W: usize = 16;
const CURSOR_H: usize = 16;

/// Visual state required to render the active pointer sprite.
#[derive(Clone, Copy, Debug)]
pub struct CursorRenderState {
    pub pos: ScreenPos,
    pub tool: PointerTool,
    pub wave_height: WaveHeight,
    pub left_down: bool,
    pub right_down: bool,
}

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

fn put_scaled_pixel(canvas: &mut Canvas<'_>, origin: ScreenPos, cx: usize, cy: usize, color: Pixel) {
    let scale = canvas.scale().factor();
    canvas.fill_rect(
        Rect::new(
            origin.x.saturating_add(cx.saturating_mul(scale)),
            origin.y.saturating_add(cy.saturating_mul(scale)),
            scale,
            scale,
        ),
        color,
    );
}

fn draw_sprite(canvas: &mut Canvas<'_>, origin: ScreenPos, rows: &[(u16, u16); CURSOR_H], fill: Pixel, outline: Pixel) {
    for (cy, &(out_bits, fill_bits)) in rows.iter().enumerate() {
        for cx in 0..CURSOR_W {
            let bit = 1u16 << CURSOR_W.saturating_sub(1).saturating_sub(cx);
            let color = if (out_bits & bit) != 0 {
                outline
            } else if (fill_bits & bit) != 0 {
                fill
            } else {
                continue;
            };
            put_scaled_pixel(canvas, origin, cx, cy, color);
        }
    }
}

#[expect(clippy::cast_possible_truncation, reason = "screen coordinates and UI scale fit in i32")]
fn draw_boat(canvas: &mut Canvas<'_>, pos: ScreenPos, wave_height: WaveHeight) {
    let scale = canvas.scale().factor() as i32;
    let bob = (wave_height.get().saturating_sub(MID_WAVE_HEIGHT.get()) / 16).saturating_mul(scale);
    let max_y = canvas.height().saturating_sub(1) as i32;
    let draw_y = (pos.y as i32).saturating_add(bob).clamp(0, max_y).cast_unsigned() as usize;
    let origin = ScreenPos::new(pos.x, draw_y);

    let sail = Pixel::rgb(248, 252, 255);
    let hull = Pixel::rgb(195, 115, 55);
    let outline = Pixel::rgb(10, 16, 26);

    for (cy, &(sail_bits, hull_bits)) in BOAT_ROWS.iter().enumerate() {
        let filled = sail_bits | hull_bits;
        let ring = (filled << 1) | (filled >> 1);
        for cx in 0..CURSOR_W {
            let bit = 1u16 << CURSOR_W.saturating_sub(1).saturating_sub(cx);
            let color = if (sail_bits & bit) != 0 {
                sail
            } else if (hull_bits & bit) != 0 {
                hull
            } else if (ring & bit) != 0 {
                outline
            } else {
                continue;
            };
            put_scaled_pixel(canvas, origin, cx, cy, color);
        }
    }
}

/// Render a resolution-scaled pointer sprite matching the active `PointerTool` and water wave height.
pub fn draw_cursor(canvas: &mut Canvas<'_>, cursor: CursorRenderState) {
    if cursor.tool == PointerTool::Boat {
        draw_boat(canvas, cursor.pos, cursor.wave_height);
        return;
    }

    let fill = if cursor.left_down {
        Pixel::rgb(110, 245, 255)
    } else if cursor.right_down {
        Pixel::rgb(255, 200, 75)
    } else {
        Pixel::rgb(248, 252, 255)
    };
    let outline = Pixel::rgb(10, 16, 26);

    let rows = match cursor.tool {
        PointerTool::Grab if cursor.left_down => &CLOSED_HAND_ROWS,
        PointerTool::Grab => &OPEN_HAND_ROWS,
        PointerTool::Drop | PointerTool::Boat => &ARROW_ROWS,
    };

    draw_sprite(canvas, cursor.pos, rows, fill, outline);
}
