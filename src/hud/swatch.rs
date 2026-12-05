// src/hud/swatch.rs

use uefi::proto::console::gop::BltPixel;

use super::glyph::GLYPH_H;
use super::glyph::GLYPH_W;
use crate::voronoi_water::Palette;

const PALETTES: [Palette; 4] = [Palette::Ocean, Palette::Lava, Palette::Emerald, Palette::Monochrome];

fn swatch_color(palette: Palette) -> BltPixel {
    match palette {
        Palette::Ocean => BltPixel::new(25, 145, 235),
        Palette::Lava => BltPixel::new(235, 75, 25),
        Palette::Emerald => BltPixel::new(25, 195, 115),
        Palette::Monochrome => BltPixel::new(190, 195, 205),
    }
}

fn palette_label(palette: Palette) -> &'static str {
    match palette {
        Palette::Ocean => "OCEAN",
        Palette::Lava => "LAVA",
        Palette::Emerald => "EMERALD",
        Palette::Monochrome => "MONO",
    }
}

struct SwatchLayout {
    start_x: usize,
    top_y: usize,
    size: usize,
    gap: usize,
}

fn compute_layout(width: usize, height: usize) -> Option<SwatchLayout> {
    if width == 0 || height == 0 {
        return None;
    }
    let scale = super::ui_scale(width);
    let pad = 7 * scale;
    let size = GLYPH_H * scale + pad * 2;
    let gap = 3 * scale;
    let total_w = PALETTES.len() * size + (PALETTES.len() - 1) * gap;

    if width < total_w + pad || height < size {
        return None;
    }

    Some(SwatchLayout {
        start_x: width - total_w,
        top_y: height - size,
        size,
        gap,
    })
}

fn fill_rect(buffer: &mut [BltPixel], width: usize, height: usize, x0: usize, y0: usize, w: usize, h: usize, color: BltPixel) {
    let y_end = (y0 + h).min(height);
    let x_end = (x0 + w).min(width);
    for y in y0..y_end {
        let row = y * width;
        buffer[row + x0..row + x_end].fill(color);
    }
}

/// Draw the active palette label (or rave Easter egg banner) and clickable swatches in the bottom-right HUD.
pub(crate) fn draw_palette_swatches(buffer: &mut [BltPixel], width: usize, height: usize, active: Palette, rave: bool) {
    let Some(layout) = compute_layout(width, height) else {
        return;
    };

    let scale = super::ui_scale(width);
    let pad = 7 * scale;
    let label = if rave { "THE SYSTEM IS DOWN" } else { palette_label(active) };
    let label_w = label.len() * GLYPH_W * scale + pad * 2;
    if layout.start_x >= label_w {
        super::draw_pill(buffer, width, height, layout.start_x - label_w, layout.top_y, label, true);
    }

    let border = scale;
    let dark = BltPixel::new(10, 16, 26);
    let highlight = BltPixel::new(248, 252, 255);

    for (i, &palette) in PALETTES.iter().enumerate() {
        let x0 = layout.start_x + i * (layout.size + layout.gap);
        let y0 = layout.top_y;
        let frame = if palette == active { highlight } else { dark };

        fill_rect(buffer, width, height, x0, y0, layout.size, layout.size, frame);
        if layout.size > border * 2 {
            let inner = layout.size - border * 2;
            fill_rect(buffer, width, height, x0 + border, y0 + border, inner, inner, swatch_color(palette));
        }
    }
}

/// Hit-test screen pixel coordinates `(px, py)` against the bottom-right palette swatches.
pub(crate) fn hit_test_swatch(width: usize, height: usize, px: usize, py: usize) -> Option<Palette> {
    let layout = compute_layout(width, height)?;
    if py < layout.top_y || py >= layout.top_y + layout.size {
        return None;
    }

    for (i, &palette) in PALETTES.iter().enumerate() {
        let x0 = layout.start_x + i * (layout.size + layout.gap);
        if px >= x0 && px < x0 + layout.size {
            return Some(palette);
        }
    }
    None
}
