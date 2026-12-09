// src/hud/banner.rs

use super::glyph::GLYPH_H;
use super::glyph::GLYPH_W;
use crate::geom::Rect;
use crate::geom::ScreenPos;
use crate::geom::ScreenSize;
use crate::gfx::UiScale;
use crate::input::HostCommand;
use crate::input::InputCommand;
use crate::input::SimCommand;
use crate::input::UiCommand;

pub(super) const TOP_RIGHT_TEXT: &str = "[?]";

#[derive(Clone, Copy)]
struct TopSegmentSpec {
    cols: usize,
    commands: Option<(InputCommand, Option<InputCommand>)>,
}

const SEP_COLS: usize = 3; // " | "

/// Exact column layout matching `hud::render` top-left status pill segments.
const TOP_SEGMENTS: [TopSegmentSpec; 6] = [
    TopSegmentSpec {
        cols: 10, // "{:>3}/{:<3}FPS"
        commands: Some((InputCommand::Host(HostCommand::CycleFrameCap), None)),
    },
    TopSegmentSpec {
        cols: 9, // " ({:>2}.{}MS)"
        commands: None,
    },
    TopSegmentSpec {
        cols: 6, // "PAUSED" / "ACTIVE"
        commands: Some((InputCommand::Sim(SimCommand::TogglePause), None)),
    },
    TopSegmentSpec {
        cols: 15, // "SPD:{} | SEEDS:{:>2}"
        commands: None,
    },
    TopSegmentSpec {
        cols: 10, // "LIGHTS:ON " / "LIGHTS:OFF" / "LIGHT:RAVE"
        commands: Some((
            InputCommand::Ui(UiCommand::ToggleLights),
            Some(InputCommand::Ui(UiCommand::ToggleRave)),
        )),
    },
    TopSegmentSpec {
        cols: 8, // "LMB:GRAB" / "LMB:DROP" / "LMB:BOAT"
        commands: Some((InputCommand::Ui(UiCommand::CycleTool), None)),
    },
];

#[derive(Clone, Copy)]
pub(super) struct TopBadge {
    pub(super) rect: Rect,
    pub(super) left_cmd: InputCommand,
    pub(super) right_cmd: Option<InputCommand>,
}

/// Single-source-of-truth geometry for interactive targets on the top status bar.
pub(super) struct TopBarLayout {
    pub(super) badges: [TopBadge; 4],
    pub(super) help_rect: Option<Rect>,
}

impl TopBarLayout {
    #[expect(clippy::indexing_slicing, reason = "const loop bounded by TOP_SEGMENTS.len() and 4 badge entries")]
    pub(super) const fn compute(screen: ScreenSize) -> Self {
        let scale = UiScale::from_width(screen.width()).factor();
        let pad = 7usize.saturating_mul(scale);
        let char_w = GLYPH_W.saturating_mul(scale);
        let box_h = GLYPH_H.saturating_mul(scale).saturating_add(pad.saturating_mul(2));

        let placeholder = TopBadge {
            rect: Rect::new(0, 0, 0, 0),
            left_cmd: InputCommand::Host(HostCommand::Quit),
            right_cmd: None,
        };
        let mut badges = [placeholder; 4];
        let mut badge_idx: usize = 0;
        let mut col: usize = 0;
        let mut seg_idx: usize = 0;

        while seg_idx < TOP_SEGMENTS.len() {
            let seg = TOP_SEGMENTS[seg_idx];
            if let Some((left_cmd, right_cmd)) = seg.commands {
                badges[badge_idx] = TopBadge {
                    rect: Rect::new(
                        pad.saturating_add(col.saturating_mul(char_w)),
                        0,
                        seg.cols.saturating_mul(char_w),
                        box_h,
                    ),
                    left_cmd,
                    right_cmd,
                };
                badge_idx = badge_idx.saturating_add(1);
            }
            col = col.saturating_add(seg.cols);
            if seg_idx.saturating_add(1) < TOP_SEGMENTS.len() && seg_idx != 0 {
                col = col.saturating_add(SEP_COLS);
            }
            seg_idx = seg_idx.saturating_add(1);
        }

        let right_w = TOP_RIGHT_TEXT.len().saturating_mul(char_w).saturating_add(pad.saturating_mul(2));
        let help_rect = if screen.width() >= right_w {
            Some(Rect::new(screen.width().saturating_sub(right_w), 0, right_w, box_h))
        } else {
            None
        };

        Self { badges, help_rect }
    }
}

/// Hit-test interactive badges on the top-left and top-right HUD pills.
pub fn hit_test_top_banner(screen: ScreenSize, pos: ScreenPos, right_click: bool) -> Option<InputCommand> {
    let layout = TopBarLayout::compute(screen);
    if let Some(help) = layout.help_rect
        && help.contains(pos)
    {
        return (!right_click).then_some(InputCommand::Ui(UiCommand::ToggleHelp));
    }
    for badge in &layout.badges {
        if badge.rect.contains(pos) {
            return if right_click { badge.right_cmd } else { Some(badge.left_cmd) };
        }
    }
    None
}
