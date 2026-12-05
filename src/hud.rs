// src/hud.rs

mod cursor;
mod glyph;
mod help;
mod swatch;

use core::fmt::Write;

pub(crate) use cursor::draw_cursor;
use glyph::GLYPH_H;
use glyph::GLYPH_W;
pub(crate) use help::draw_help_overlay;
pub(crate) use swatch::draw_palette_swatches;
pub(crate) use swatch::hit_test_swatch;
use uefi::proto::console::gop::BltPixel;
use uefi::system;

use crate::app::action::Action;
use crate::stack_buf::StackBuf;
use crate::voronoi_water::Palette;

const TOP_RIGHT_TEXT: &str = "[?]";

#[cfg(target_arch = "aarch64")]
const TARGET_ARCH: &str = "aarch64";
#[cfg(target_arch = "x86_64")]
const TARGET_ARCH: &str = "x86_64";
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
const TARGET_ARCH: &str = "unknown";

/// Frame telemetry and simulation snapshot rendered by the HUD overlay.
pub(crate) struct HudState {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) fps: u32,
    pub(crate) target_fps: Option<u64>,
    pub(crate) work_tenths_ms: u32,
    pub(crate) paused: bool,
    pub(crate) speed: i32,
    pub(crate) seeds: usize,
    pub(crate) palette: Palette,
    pub(crate) lights_on: bool,
    pub(crate) rave: bool,
    pub(crate) drop_mode: bool,
}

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

/// Render the top status pills, bottom firmware telemetry banner, and palette swatches.
pub(crate) fn render(buffer: &mut [BltPixel], state: &HudState) {
    let (width, height) = (state.width, state.height);
    let status = if state.paused { "PAUSED" } else { "ACTIVE" };
    let lights = if state.rave {
        "LIGHT:RAVE"
    } else if state.lights_on {
        "LIGHTS:ON "
    } else {
        "LIGHTS:OFF"
    };
    let pointer_mode = if state.drop_mode { "LMB:DROP" } else { "LMB:GRAB" };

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
        state.speed,
        state.seeds,
        lights,
        pointer_mode,
    );
    draw_pill(buffer, width, height, 0, 0, top.as_str(), false);

    let scale = ui_scale(width);
    let pad = 7 * scale;
    let right_w = TOP_RIGHT_TEXT.len() * GLYPH_W * scale + pad * 2;
    if width >= right_w {
        draw_pill(buffer, width, height, width - right_w, 0, TOP_RIGHT_TEXT, false);
    }

    draw_palette_swatches(buffer, width, height, state.palette, state.rave);

    let uefi_revision = system::uefi_revision();
    let firmware_vendor = system::firmware_vendor();
    let mut bottom = StackBuf::<112>::new();
    let _ = write!(
        bottom,
        "{} | UEFI {}.{} ({}) | {}x{}",
        TARGET_ARCH,
        uefi_revision.major(),
        uefi_revision.minor(),
        firmware_vendor,
        width,
        height,
    );
    let box_h = GLYPH_H * scale + 14 * scale;
    draw_pill(buffer, width, height, 0, height.saturating_sub(box_h), bottom.as_str(), true);
}

/// Hit-test fixed-column interactive badges on the top-left and top-right HUD pills (`right_click` toggles rave on lights).
pub(crate) fn hit_test_top_banner(width: usize, height: usize, px: usize, py: usize, right_click: bool) -> Option<Action> {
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
        return (!right_click).then_some(Action::ToggleHelp);
    }

    if px < pad {
        return None;
    }
    match (px - pad) / char_w {
        0..=9 if !right_click => Some(Action::CycleFrameCap),
        22..=27 if !right_click => Some(Action::TogglePause),
        50..=59 => Some(if right_click { Action::ToggleRave } else { Action::ToggleLights }),
        63..=70 if !right_click => Some(Action::TogglePointerMode),
        _ => None,
    }
}
