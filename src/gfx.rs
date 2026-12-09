// src/gfx.rs

use bytemuck::Pod;
use bytemuck::Zeroable;

use crate::geom::Rect;
use crate::geom::ScreenSize;

/// 32-bit framebuffer pixel laid out in `BGRX` order matching UEFI GOP `BltPixel`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Pod, Zeroable)]
pub struct Pixel {
    pub blue: u8,
    pub green: u8,
    pub red: u8,
    pub reserved: u8,
}

impl Pixel {
    pub const fn rgb(red: u8, green: u8, blue: u8) -> Self {
        Self {
            blue,
            green,
            red,
            reserved: 0,
        }
    }
}

/// Discrete integer UI scaling factor (`2x..=4x`) derived from horizontal screen resolution.
#[repr(usize)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum UiScale {
    X2 = 2,
    X3 = 3,
    X4 = 4,
}

impl UiScale {
    /// Derive the UI scaling factor for a given screen width in pixels.
    pub const fn from_width(width: usize) -> Self {
        match width / 640 {
            0..=2 => Self::X2,
            3 => Self::X3,
            _ => Self::X4,
        }
    }

    /// Return the integer pixel multiplier (`2`, `3`, or `4`).
    pub const fn factor(self) -> usize {
        self as usize
    }
}

/// Borrowed mutable 2D pixel surface for zero-allocation software rendering.
#[derive(Debug)]
pub struct Canvas<'a> {
    pixels: &'a mut [Pixel],
    size: ScreenSize,
    scale: UiScale,
}

impl<'a> Canvas<'a> {
    pub fn new(pixels: &'a mut [Pixel], size: ScreenSize) -> Self {
        debug_assert!(pixels.len() >= size.width().saturating_mul(size.height()));
        Self {
            pixels,
            size,
            scale: UiScale::from_width(size.width()),
        }
    }

    pub const fn size(&self) -> ScreenSize {
        self.size
    }

    pub const fn width(&self) -> usize {
        self.size.width()
    }

    pub const fn height(&self) -> usize {
        self.size.height()
    }

    pub const fn scale(&self) -> UiScale {
        self.scale
    }

    pub const fn pixels(&self) -> &[Pixel] {
        self.pixels
    }

    pub const fn pixels_mut(&mut self) -> &mut [Pixel] {
        self.pixels
    }

    pub fn fill_rect(&mut self, rect: Rect, color: Pixel) {
        let y_end = rect.y.saturating_add(rect.height).min(self.height());
        let x_end = rect.x.saturating_add(rect.width).min(self.width());
        if rect.x >= x_end {
            return;
        }
        let width = self.width();
        for y in rect.y..y_end {
            let row = y.saturating_mul(width);
            if let Some(span) = self.pixels.get_mut(row.saturating_add(rect.x)..row.saturating_add(x_end)) {
                span.fill(color);
            }
        }
    }

    /// Dim pixels inside `rect` to ~18.75% (`3/16`) brightness for translucent HUD backdrops.
    pub fn dim_rect(&mut self, rect: Rect) {
        let y_end = rect.y.saturating_add(rect.height).min(self.height());
        let x_end = rect.x.saturating_add(rect.width).min(self.width());
        if rect.x >= x_end {
            return;
        }
        let width = self.width();
        for y in rect.y..y_end {
            let row = y.saturating_mul(width);
            if let Some(span) = self.pixels.get_mut(row.saturating_add(rect.x)..row.saturating_add(x_end)) {
                for px in span {
                    px.red = (px.red >> 3).saturating_add(px.red >> 4);
                    px.green = (px.green >> 3).saturating_add(px.green >> 4);
                    px.blue = (px.blue >> 3).saturating_add(px.blue >> 4);
                }
            }
        }
    }

    /// Blit an 8x8 monochrome glyph scaled by `self.scale` at `(base_x, base_y)`.
    pub fn draw_glyph(&mut self, base_x: usize, base_y: usize, bitmap: [u8; 8], color: Pixel) {
        let scale = self.scale.factor();
        for (gy, bits) in bitmap.iter().enumerate() {
            for gx in 0..8usize {
                if (bits >> 7usize.saturating_sub(gx)) & 1 != 0 {
                    self.fill_rect(
                        Rect::new(
                            base_x.saturating_add(gx.saturating_mul(scale)),
                            base_y.saturating_add(gy.saturating_mul(scale)),
                            scale,
                            scale,
                        ),
                        color,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[expect(clippy::large_stack_arrays, reason = "no_std host unit test allocates framebuffer on stack")]
    fn canvas_fill_and_dim_rect() {
        let size = ScreenSize::new_clamped(640, 480);
        let mut buf = [Pixel::rgb(160, 80, 32); 640 * 480];
        let mut canvas = Canvas::new(&mut buf, size);

        assert_eq!(canvas.scale(), UiScale::X2);
        canvas.dim_rect(Rect::new(0, 0, 4, 4));
        assert_eq!(canvas.pixels().first(), Some(&Pixel::rgb(30, 15, 6)));

        let accent = Pixel::rgb(255, 255, 255);
        canvas.fill_rect(Rect::new(2, 2, 2, 2), accent);
        assert_eq!(canvas.pixels().get(2 * 640 + 2), Some(&accent));
        assert_eq!(canvas.pixels().first(), Some(&Pixel::rgb(30, 15, 6)));
    }

    #[test]
    fn ui_scale_steps_across_resolution_tiers() {
        assert_eq!(UiScale::from_width(1), UiScale::X2);
        assert_eq!(UiScale::from_width(640), UiScale::X2);
        assert_eq!(UiScale::from_width(1280), UiScale::X2);
        assert_eq!(UiScale::from_width(1920), UiScale::X3);
        assert_eq!(UiScale::from_width(2560), UiScale::X4);
        assert_eq!(UiScale::from_width(3840), UiScale::X4);
    }
}
