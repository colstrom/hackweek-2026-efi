// src/hud.rs

mod banner;
mod cursor;
mod glyph;
mod help;
mod swatch;

use core::fmt::Write;

use banner::TOP_RIGHT_TEXT;
use banner::TopBarLayout;
pub use banner::hit_test_top_banner;
pub use cursor::CursorRenderState;
pub use cursor::draw_cursor;
use glyph::GLYPH_H;
use glyph::GLYPH_W;
pub use help::draw_help_overlay;
pub(crate) use swatch::draw_palette_swatches;
pub use swatch::hit_test_swatch;

use crate::geom::Rect;
use crate::gfx::Canvas;
use crate::gfx::Pixel;
use crate::input::PointerTool;
use crate::stack_buf::StackBuf;
use crate::water::Palette;
use crate::water::SeedCount;
use crate::water::WaveSpeed;

/// Frame telemetry and simulation snapshot rendered by the HUD overlay.
#[derive(Debug)]
pub struct HudState<'a> {
    pub fps: u32,
    pub target_fps: Option<u64>,
    pub work_tenths_ms: u32,
    pub paused: bool,
    pub speed: WaveSpeed,
    pub seeds: SeedCount,
    pub palette: Palette,
    pub lights_on: bool,
    pub rave: bool,
    pub tool: PointerTool,
    pub platform_banner: &'a str,
}

pub(super) fn draw_shadow_text(canvas: &mut Canvas<'_>, left_x: usize, top_y: usize, text: &str, max_chars: usize) {
    let scale = canvas.scale().factor();
    let char_w = GLYPH_W.saturating_mul(scale);
    let shadow = Pixel::rgb(6, 10, 18);
    let fg = Pixel::rgb(248, 250, 255);
    let shadow_offset = (scale / 2).max(1);

    for (idx, byte) in text.bytes().take(max_chars).enumerate() {
        let base_x = left_x.saturating_add(idx.saturating_mul(char_w));
        if base_x.saturating_add(char_w) > canvas.width() {
            break;
        }
        let bitmap = glyph::bitmap(byte);
        canvas.draw_glyph(
            base_x.saturating_add(shadow_offset),
            top_y.saturating_add(shadow_offset),
            bitmap,
            shadow,
        );
        canvas.draw_glyph(base_x, top_y, bitmap, fg);
    }
}

pub(super) fn draw_pill(canvas: &mut Canvas<'_>, left_x: usize, top_y: usize, text: &str, top_border: bool) {
    if left_x >= canvas.width() || top_y >= canvas.height() {
        return;
    }

    let scale = canvas.scale().factor();
    let pad = 7usize.saturating_mul(scale);
    let char_w = GLYPH_W.saturating_mul(scale);
    let char_h = GLYPH_H.saturating_mul(scale);

    let box_w = text
        .len()
        .saturating_mul(char_w)
        .saturating_add(pad.saturating_mul(2))
        .min(canvas.width().saturating_sub(left_x));
    let box_h = char_h
        .saturating_add(pad.saturating_mul(2))
        .min(canvas.height().saturating_sub(top_y));

    canvas.dim_rect(Rect::new(left_x, top_y, box_w, box_h));
    if box_h > 0 {
        let border_y = if top_border {
            top_y
        } else {
            top_y.saturating_add(box_h).saturating_sub(1)
        };
        canvas.fill_rect(Rect::new(left_x, border_y, box_w, 1), Pixel::rgb(110, 145, 185));
    }

    draw_shadow_text(canvas, left_x.saturating_add(pad), top_y.saturating_add(pad), text, text.len());
}

/// Render the top status pills, bottom telemetry banner, and palette swatches.
pub fn render(canvas: &mut Canvas<'_>, state: &HudState<'_>) {
    let status = if state.paused { "PAUSED" } else { "ACTIVE" };
    let lights = if state.rave {
        "LIGHT:RAVE"
    } else if state.lights_on {
        "LIGHTS:ON "
    } else {
        "LIGHTS:OFF"
    };

    let mut top = StackBuf::<96>::new();
    match state.target_fps {
        Some(target) => {
            let _ = write!(top, "{:>3}/{:<3}FPS", state.fps, target);
        }
        None => {
            let _ = write!(top, "{:>3}/MAXFPS", state.fps);
        }
    }
    let _ = write!(
        top,
        " ({:>2}.{}MS) | {} | SPD:{} | SEEDS:{:>2} | {} | {}",
        state.work_tenths_ms / 10,
        state.work_tenths_ms % 10,
        status,
        state.speed.get(),
        state.seeds.get(),
        lights,
        state.tool.badge(),
    );
    draw_pill(canvas, 0, 0, top.as_str(), false);

    let layout = TopBarLayout::compute(canvas.size());
    if let Some(help) = layout.help_rect {
        draw_pill(canvas, help.x, help.y, TOP_RIGHT_TEXT, false);
    }

    draw_palette_swatches(canvas, state.palette, state.rave);

    if !state.platform_banner.is_empty() {
        let scale = canvas.scale().factor();
        let box_h = GLYPH_H.saturating_mul(scale).saturating_add(14usize.saturating_mul(scale));
        draw_pill(canvas, 0, canvas.height().saturating_sub(box_h), state.platform_banner, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::ScreenPos;
    use crate::geom::ScreenSize;
    use crate::hud::banner::TopBarLayout;
    use crate::hud::hit_test_swatch;
    use crate::input::HostCommand;
    use crate::input::InputCommand;
    use crate::input::SimCommand;
    use crate::input::UiCommand;
    use crate::water::Palette;

    #[test]
    fn top_banner_hit_targets_match_layout() {
        let screen = ScreenSize::new_clamped(1920, 1080);
        let layout = TopBarLayout::compute(screen);

        let center = |r: Rect| ScreenPos::new(r.x + r.width / 2, r.y + r.height / 2);
        let badge_rect = |cmd: InputCommand| layout.badges.iter().find(|b| b.left_cmd == cmd).unwrap().rect;

        let fps_cmd = InputCommand::Host(HostCommand::CycleFrameCap);
        let pause_cmd = InputCommand::Sim(SimCommand::TogglePause);
        let lights_cmd = InputCommand::Ui(UiCommand::ToggleLights);
        let rave_cmd = InputCommand::Ui(UiCommand::ToggleRave);
        let tool_cmd = InputCommand::Ui(UiCommand::CycleTool);
        let help_cmd = InputCommand::Ui(UiCommand::ToggleHelp);

        assert_eq!(hit_test_top_banner(screen, center(badge_rect(fps_cmd)), false), Some(fps_cmd));
        assert_eq!(hit_test_top_banner(screen, center(badge_rect(pause_cmd)), false), Some(pause_cmd));
        assert_eq!(hit_test_top_banner(screen, center(badge_rect(lights_cmd)), false), Some(lights_cmd));
        assert_eq!(hit_test_top_banner(screen, center(badge_rect(lights_cmd)), true), Some(rave_cmd));
        assert_eq!(hit_test_top_banner(screen, center(badge_rect(tool_cmd)), false), Some(tool_cmd));
        assert_eq!(
            hit_test_top_banner(screen, center(layout.help_rect.unwrap()), false),
            Some(help_cmd)
        );
    }

    #[test]
    fn swatch_hit_test_selects_last_palette() {
        let screen = ScreenSize::new_clamped(640, 480);
        assert_eq!(hit_test_swatch(screen, ScreenPos::new(635, 475)), Some(Palette::Monochrome));
    }
}
