// src/hud/help.rs

use uefi::proto::console::gop::BltPixel;

use super::glyph;
use super::glyph::GLYPH_H;
use super::glyph::GLYPH_W;

const HELP_LINES: [&str; 15] = [
    "CONTROLS & SHORTCUTS",
    "--------------------",
    "[SPACE]    PAUSE / RESUME",
    "[M]        CAUSTICS / PIXEL WEB",
    "[P / 1-4]  CYCLE / SELECT PALETTE",
    "[L]        LIGHT SWITCH (SHIFT:RAVE)",
    "[G]        TOOL: GRAB / DROP / BOAT",
    "[, / .]    ADJUST SEED COUNT",
    "[- / +]    ADJUST WAVE SPEED",
    "[[ / ]]    CYCLE GOP RESOLUTION",
    "[F]        CYCLE FPS CAP",
    "[I]        INVERT SCROLL WHEEL",
    "[R / MMB]  RESET SIMULATION",
    "[LMB/RMB]  TOOL ACTION & SHOCKWAVE",
    "[? / H]    TOGGLE HELP / HIDE HUD",
];

fn fill_glyph(
    buffer: &mut [BltPixel],
    width: usize,
    height: usize,
    base_x: usize,
    base_y: usize,
    bitmap: [u8; 8],
    scale: usize,
    color: BltPixel,
) {
    for (gy, bits) in bitmap.iter().enumerate() {
        for gx in 0..GLYPH_W {
            if (bits >> (7 - gx)) & 1 != 0 {
                for sy in 0..scale {
                    let py = base_y + gy * scale + sy;
                    if py >= height {
                        break;
                    }
                    let start = py * width + base_x + gx * scale;
                    let end = (start + scale).min(py * width + width);
                    if start < end {
                        buffer[start..end].fill(color);
                    }
                }
            }
        }
    }
}

/// Render a centered translucent modal listing all keyboard and pointer controls.
pub(crate) fn draw_help_overlay(buffer: &mut [BltPixel], width: usize, height: usize) {
    if width == 0 || height == 0 {
        return;
    }

    let scale = super::ui_scale(width);
    let char_w = GLYPH_W * scale;
    let char_h = GLYPH_H * scale;
    let line_h = char_h + 6 * scale;
    let pad = 10 * scale;

    let max_cols = HELP_LINES.iter().map(|s| s.len()).max().unwrap_or(0);
    let box_w = (max_cols * char_w + pad * 2).min(width);
    let box_h = (HELP_LINES.len() * line_h + pad * 2).min(height);
    let left_x = (width - box_w) / 2;
    let top_y = (height - box_h) / 2;

    // 1. Unified translucent backdrop (~18% brightness) + top/bottom borders
    for y in top_y..(top_y + box_h).min(height) {
        let row = y * width;
        for px in &mut buffer[row + left_x..row + left_x + box_w] {
            px.red = (px.red >> 3) + (px.red >> 4);
            px.green = (px.green >> 3) + (px.green >> 4);
            px.blue = (px.blue >> 3) + (px.blue >> 4);
        }
    }
    let border = BltPixel::new(110, 145, 185);
    if box_h > 0 {
        let top_row = top_y * width;
        let bot_row = (top_y + box_h - 1) * width;
        buffer[top_row + left_x..top_row + left_x + box_w].fill(border);
        buffer[bot_row + left_x..bot_row + left_x + box_w].fill(border);
    }

    // 2. Render evenly spaced lines with drop shadow
    let shadow = BltPixel::new(6, 10, 18);
    let fg = BltPixel::new(248, 250, 255);
    let shadow_offset = (scale / 2).max(1);

    for (row_idx, line) in HELP_LINES.iter().enumerate() {
        let text_y = top_y + pad + row_idx * line_h;
        if text_y + char_h > top_y + box_h {
            break;
        }
        for (col_idx, byte) in line.bytes().enumerate() {
            let base_x = left_x + pad + col_idx * char_w;
            if base_x + char_w > left_x + box_w {
                break;
            }
            let bitmap = glyph::bitmap(byte);
            fill_glyph(
                buffer,
                width,
                height,
                base_x + shadow_offset,
                text_y + shadow_offset,
                bitmap,
                scale,
                shadow,
            );
            fill_glyph(buffer, width, height, base_x, text_y, bitmap, scale, fg);
        }
    }
}
