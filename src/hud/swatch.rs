// src/hud/swatch.rs

use strum::VariantArray;

use super::glyph::GLYPH_H;
use super::glyph::GLYPH_W;
use crate::geom::Rect;
use crate::geom::ScreenPos;
use crate::geom::ScreenSize;
use crate::gfx::Canvas;
use crate::gfx::Pixel;
use crate::gfx::ui_scale;
use crate::water::Palette;

const fn swatch_color(palette: Palette) -> Pixel {
    match palette {
        Palette::Ocean => Pixel::rgb(25, 145, 235),
        Palette::Lava => Pixel::rgb(235, 75, 25),
        Palette::Emerald => Pixel::rgb(25, 195, 115),
        Palette::Monochrome => Pixel::rgb(190, 195, 205),
    }
}

const fn palette_label(palette: Palette) -> &'static str {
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

impl SwatchLayout {
    fn compute(screen: ScreenSize) -> Option<Self> {
        if screen.is_empty() {
            return None;
        }
        let scale = ui_scale(screen.width);
        let pad = 7 * scale;
        let size = GLYPH_H * scale + pad * 2;
        let gap = 3 * scale;
        let count = Palette::VARIANTS.len();
        let total_w = count * size + (count - 1) * gap;

        if screen.width < total_w + pad || screen.height < size {
            return None;
        }

        Some(Self {
            start_x: screen.width - total_w,
            top_y: screen.height - size,
            size,
            gap,
        })
    }

    const fn rect_for(&self, index: usize) -> Rect {
        Rect::new(self.start_x + index * (self.size + self.gap), self.top_y, self.size, self.size)
    }
}

/// Draw the active palette label (or rave Easter egg banner) and clickable swatches in the bottom-right HUD.
pub(crate) fn draw_palette_swatches(canvas: &mut Canvas<'_>, active: Palette, rave: bool) {
    let Some(layout) = SwatchLayout::compute(canvas.size()) else {
        return;
    };

    let scale = canvas.scale();
    let pad = 7 * scale;
    let label = if rave { "THE SYSTEM IS DOWN" } else { palette_label(active) };
    let label_w = label.len() * GLYPH_W * scale + pad * 2;
    if layout.start_x >= label_w {
        super::draw_pill(canvas, layout.start_x - label_w, layout.top_y, label, true);
    }

    let border = scale;
    let dark = Pixel::rgb(10, 16, 26);
    let highlight = Pixel::rgb(248, 252, 255);

    for (i, &palette) in Palette::VARIANTS.iter().enumerate() {
        let outer = layout.rect_for(i);
        let frame = if palette == active { highlight } else { dark };
        canvas.fill_rect(outer, frame);

        if layout.size > border * 2 {
            let inner = layout.size - border * 2;
            canvas.fill_rect(Rect::new(outer.x + border, outer.y + border, inner, inner), swatch_color(palette));
        }
    }
}

/// Hit-test screen pixel coordinates `pos` against the bottom-right palette swatches.
pub fn hit_test_swatch(screen: ScreenSize, pos: ScreenPos) -> Option<Palette> {
    let layout = SwatchLayout::compute(screen)?;
    Palette::VARIANTS
        .iter()
        .enumerate()
        .find_map(|(i, &palette)| layout.rect_for(i).contains(pos).then_some(palette))
}
