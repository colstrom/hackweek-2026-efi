// src/hud/swatch.rs

use strum::VariantArray;

use super::glyph::GLYPH_H;
use super::glyph::GLYPH_W;
use crate::geom::Rect;
use crate::geom::ScreenPos;
use crate::geom::ScreenSize;
use crate::gfx::Canvas;
use crate::gfx::Pixel;
use crate::gfx::UiScale;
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
    const fn compute(screen: ScreenSize) -> Option<Self> {
        let scale = UiScale::from_width(screen.width()).factor();
        let pad = 7usize.saturating_mul(scale);
        let size = GLYPH_H.saturating_mul(scale).saturating_add(pad.saturating_mul(2));
        let gap = 3usize.saturating_mul(scale);
        let count = Palette::VARIANTS.len();
        let total_w = count
            .saturating_mul(size)
            .saturating_add(count.saturating_sub(1).saturating_mul(gap));

        if screen.width() < total_w.saturating_add(pad) || screen.height() < size {
            return None;
        }

        Some(Self {
            start_x: screen.width().saturating_sub(total_w),
            top_y: screen.height().saturating_sub(size),
            size,
            gap,
        })
    }

    const fn rect_for(&self, index: usize) -> Rect {
        let stride = self.size.saturating_add(self.gap);
        Rect::new(
            self.start_x.saturating_add(index.saturating_mul(stride)),
            self.top_y,
            self.size,
            self.size,
        )
    }
}

/// Draw the active palette label (or rave Easter egg banner) and clickable swatches in the bottom-right HUD.
pub(crate) fn draw_palette_swatches(canvas: &mut Canvas<'_>, active: Palette, rave: bool) {
    let Some(layout) = SwatchLayout::compute(canvas.size()) else {
        return;
    };

    let scale = canvas.scale().factor();
    let pad = 7usize.saturating_mul(scale);
    let label = if rave { "THE SYSTEM IS DOWN" } else { palette_label(active) };
    let label_w = label
        .len()
        .saturating_mul(GLYPH_W)
        .saturating_mul(scale)
        .saturating_add(pad.saturating_mul(2));
    if layout.start_x >= label_w {
        super::draw_pill(canvas, layout.start_x.saturating_sub(label_w), layout.top_y, label, true);
    }

    let border = scale;
    let dark = Pixel::rgb(10, 16, 26);
    let highlight = Pixel::rgb(248, 252, 255);

    for (i, &palette) in Palette::VARIANTS.iter().enumerate() {
        let outer = layout.rect_for(i);
        let frame = if palette == active { highlight } else { dark };
        canvas.fill_rect(outer, frame);

        let double_border = border.saturating_mul(2);
        if layout.size > double_border {
            let inner = layout.size.saturating_sub(double_border);
            canvas.fill_rect(
                Rect::new(outer.x.saturating_add(border), outer.y.saturating_add(border), inner, inner),
                swatch_color(palette),
            );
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
