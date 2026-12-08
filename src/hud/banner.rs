// src/hud/banner.rs

use super::glyph::GLYPH_H;
use super::glyph::GLYPH_W;
use crate::geom::Rect;
use crate::geom::ScreenPos;
use crate::geom::ScreenSize;
use crate::gfx::ui_scale;
use crate::input::Action;

pub(super) const TOP_RIGHT_TEXT: &str = "[?]";

/// Single-source-of-truth geometry for interactive targets on the top status bar.
pub(super) struct TopBarLayout {
    pub(super) fps_rect: Rect,
    pub(super) status_rect: Rect,
    pub(super) lights_rect: Rect,
    pub(super) tool_rect: Rect,
    pub(super) help_rect: Option<Rect>,
}

impl TopBarLayout {
    pub(super) fn compute(screen: ScreenSize) -> Option<Self> {
        if screen.is_empty() {
            return None;
        }
        let scale = ui_scale(screen.width);
        let pad = 7 * scale;
        let char_w = GLYPH_W * scale;
        let box_h = GLYPH_H * scale + pad * 2;

        let col_rect = |start_col: usize, cols: usize| Rect::new(pad + start_col * char_w, 0, cols * char_w, box_h);

        // Top-left format: "{:>3}/{:<3}FPS ({:>2}.{}MS) | {} | SPD:{} | SEEDS:{:>2} | {} | {}"
        // Columns:           0..10                22..28                   50..60  63..71
        let right_w = TOP_RIGHT_TEXT.len() * char_w + pad * 2;
        let help_rect = (screen.width >= right_w).then(|| Rect::new(screen.width - right_w, 0, right_w, box_h));

        Some(Self {
            fps_rect: col_rect(0, 10),
            status_rect: col_rect(22, 6),
            lights_rect: col_rect(50, 10),
            tool_rect: col_rect(63, 8),
            help_rect,
        })
    }
}

/// Hit-test interactive badges on the top-left and top-right HUD pills.
pub fn hit_test_top_banner(screen: ScreenSize, pos: ScreenPos, right_click: bool) -> Option<Action> {
    let layout = TopBarLayout::compute(screen)?;
    if let Some(help) = layout.help_rect
        && help.contains(pos)
    {
        return (!right_click).then_some(Action::ToggleHelp);
    }
    if layout.lights_rect.contains(pos) {
        return Some(if right_click { Action::ToggleRave } else { Action::ToggleLights });
    }
    if right_click {
        return None;
    }
    if layout.fps_rect.contains(pos) {
        Some(Action::CycleFrameCap)
    } else if layout.status_rect.contains(pos) {
        Some(Action::TogglePause)
    } else if layout.tool_rect.contains(pos) {
        Some(Action::TogglePointerMode)
    } else {
        None
    }
}
