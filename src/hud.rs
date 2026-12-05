// src/hud.rs

mod cursor;
mod glyph;
mod help;
mod swatch;

pub(crate) use cursor::draw_cursor;
use glyph::GLYPH_H;
use glyph::GLYPH_W;
pub(crate) use help::draw_help_overlay;
pub(crate) use swatch::draw_palette_swatches;
pub(crate) use swatch::hit_test_swatch;
use uefi::proto::console::gop::BltPixel;

use crate::app::action::Action;

const TOP_RIGHT_TEXT: &str = "[?] | [H]";

pub(super) fn ui_scale(width: usize) -> usize {
    (width / 640).clamp(2, 4)
}

fn fill_glyph_scaled(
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

pub(super) fn draw_pill(buffer: &mut [BltPixel], width: usize, height: usize, left_x: usize, top_y: usize, text: &str, top_border: bool) {
    if width == 0 || height == 0 || left_x >= width || top_y >= height {
        return;
    }

    let scale = ui_scale(width);
    let pad = 7 * scale;
    let char_w = GLYPH_W * scale;
    let char_h = GLYPH_H * scale;

    let box_w = (text.len() * char_w + pad * 2).min(width - left_x);
    let box_h = (char_h + pad * 2).min(height - top_y);

    // 1. Deep translucent backdrop (~18% brightness) + crisp accent border
    for y in top_y..(top_y + box_h).min(height) {
        let row = y * width;
        for px in &mut buffer[row + left_x..row + left_x + box_w] {
            px.red = (px.red >> 3) + (px.red >> 4);
            px.green = (px.green >> 3) + (px.green >> 4);
            px.blue = (px.blue >> 3) + (px.blue >> 4);
        }
    }
    if box_h > 0 {
        let border_y = if top_border { top_y } else { top_y + box_h - 1 };
        let border_row = border_y * width;
        buffer[border_row + left_x..border_row + left_x + box_w].fill(BltPixel::new(110, 145, 185));
    }

    // 2. Render crisp glyphs with a 1px dark drop shadow for high contrast over bright foam
    let shadow = BltPixel::new(6, 10, 18);
    let fg = BltPixel::new(248, 250, 255);
    let shadow_offset = (scale / 2).max(1);
    let text_y = top_y + pad;

    for (idx, byte) in text.bytes().enumerate() {
        let base_x = left_x + pad + idx * char_w;
        if base_x + char_w > width {
            break;
        }
        let bitmap = glyph::bitmap(byte);
        fill_glyph_scaled(
            buffer,
            width,
            height,
            base_x + shadow_offset,
            text_y + shadow_offset,
            bitmap,
            scale,
            shadow,
        );
        fill_glyph_scaled(buffer, width, height, base_x, text_y, bitmap, scale, fg);
    }
}

/// Render the top-left status banner and top-right `[?] | [H]` action pill.
pub(crate) fn draw_top_banner(buffer: &mut [BltPixel], width: usize, height: usize, text: &str) {
    draw_pill(buffer, width, height, 0, 0, text, false);

    let scale = ui_scale(width);
    let pad = 7 * scale;
    let right_w = TOP_RIGHT_TEXT.len() * GLYPH_W * scale + pad * 2;
    if width >= right_w {
        draw_pill(buffer, width, height, width - right_w, 0, TOP_RIGHT_TEXT, false);
    }
}

/// Render a high-contrast telemetry banner docked to the bottom-left edge of the framebuffer.
pub(crate) fn draw_bottom_banner(buffer: &mut [BltPixel], width: usize, height: usize, text: &str) {
    let scale = ui_scale(width);
    let box_h = GLYPH_H * scale + 14 * scale;
    draw_pill(buffer, width, height, 0, height.saturating_sub(box_h), text, true);
}

/// Hit-test fixed-column interactive badges on the top-left and top-right HUD pills.
pub(crate) fn hit_test_top_banner(width: usize, height: usize, px: usize, py: usize) -> Option<Action> {
    if width == 0 || height == 0 {
        return None;
    }
    let scale = ui_scale(width);
    let pad = 7 * scale;
    let char_w = GLYPH_W * scale;
    let box_h = GLYPH_H * scale + pad * 2;
    if py >= box_h {
        return None;
    }

    let right_w = TOP_RIGHT_TEXT.len() * char_w + pad * 2;
    if width >= right_w && px >= width - right_w {
        let local_x = px - (width - right_w);
        if local_x < pad {
            return None;
        }
        return match (local_x - pad) / char_w {
            0..=2 => Some(Action::ToggleHelp),
            6..=8 => Some(Action::ToggleHud),
            _ => None,
        };
    }

    if px < pad {
        return None;
    }
    match (px - pad) / char_w {
        0..=9 => Some(Action::CycleFrameCap),
        22..=27 => Some(Action::TogglePause),
        50..=59 => Some(Action::ToggleLights),
        _ => None,
    }
}
