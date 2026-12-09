// src/hud/help.rs

use super::glyph::GLYPH_H;
use super::glyph::GLYPH_W;
use crate::geom::Rect;
use crate::gfx::Canvas;
use crate::gfx::Pixel;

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

/// Render a centered translucent modal listing all keyboard and pointer controls.
pub fn draw_help_overlay(canvas: &mut Canvas<'_>) {
    let scale = canvas.scale().factor();
    let char_w = GLYPH_W.saturating_mul(scale);
    let char_h = GLYPH_H.saturating_mul(scale);
    let line_h = char_h.saturating_add(6usize.saturating_mul(scale));
    let pad = 10usize.saturating_mul(scale);

    let max_cols = HELP_LINES.iter().map(|s| s.len()).max().unwrap_or(0);
    let box_w = max_cols
        .saturating_mul(char_w)
        .saturating_add(pad.saturating_mul(2))
        .min(canvas.width());
    let box_h = HELP_LINES
        .len()
        .saturating_mul(line_h)
        .saturating_add(pad.saturating_mul(2))
        .min(canvas.height());
    let left_x = canvas.width().saturating_sub(box_w) / 2;
    let top_y = canvas.height().saturating_sub(box_h) / 2;

    canvas.dim_rect(Rect::new(left_x, top_y, box_w, box_h));
    let border = Pixel::rgb(110, 145, 185);
    if box_h > 0 {
        canvas.fill_rect(Rect::new(left_x, top_y, box_w, 1), border);
        canvas.fill_rect(Rect::new(left_x, top_y.saturating_add(box_h).saturating_sub(1), box_w, 1), border);
    }

    #[expect(clippy::arithmetic_side_effects, reason = "char_w is GLYPH_W * scale >= 16")]
    for (row_idx, line) in HELP_LINES.iter().enumerate() {
        let text_y = top_y.saturating_add(pad).saturating_add(row_idx.saturating_mul(line_h));
        if text_y.saturating_add(char_h) > top_y.saturating_add(box_h) {
            break;
        }
        let max_chars = box_w.saturating_sub(pad) / char_w;
        super::draw_shadow_text(canvas, left_x.saturating_add(pad), text_y, line, max_chars);
    }
}
