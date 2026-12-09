// src/water/palette.rs

use strum::EnumIter;
use strum::FromRepr;
use strum::VariantArray;

use crate::gfx::Pixel;

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "val is clamped to 0..=255")]
const fn clamp_u8(val: i32) -> u8 {
    if val < 0 {
        0
    } else if val > 255 {
        255
    } else {
        val as u8
    }
}

/// Color theme used to shade procedural water waves and caustic ridges.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, EnumIter, FromRepr, VariantArray)]
#[repr(u8)]
pub enum Palette {
    #[default]
    Ocean = 0,
    Lava = 1,
    Emerald = 2,
    Monochrome = 3,
}

impl Palette {
    /// Advance to the next color palette in sequence.
    #[must_use = "returns the next palette without mutating self"]
    #[expect(
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        reason = "VARIANTS.len() is non-zero and modulo guarantees valid index"
    )]
    pub const fn next(self) -> Self {
        let next = (self as usize).saturating_add(1) % Self::VARIANTS.len();
        Self::VARIANTS[next]
    }

    /// Pick a non-sequential palette from a pseudo-random seed value.
    #[expect(
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        reason = "VARIANTS.len() is non-zero and modulo guarantees valid index"
    )]
    pub const fn from_hash(seed: u32) -> Self {
        let idx = ((seed >> 16) as usize) % Self::VARIANTS.len();
        Self::VARIANTS[idx]
    }

    /// Map procedural wave intensity (`0..=63`) and caustic ridge foam (`0..=180`) to a pixel.
    #[inline]
    #[expect(clippy::arithmetic_side_effects, reason = "wave (0..=63) and foam (0..=255) cannot overflow i32")]
    pub const fn shade(self, wave: i32, foam: i32) -> Pixel {
        let (r, g, b) = match self {
            Self::Ocean => (10 + (foam >> 1), 65 + wave + foam, 140 + wave + foam),
            Self::Lava => (130 + wave + foam, 25 + (wave >> 1) + (foam >> 1), 10 + (foam >> 3)),
            Self::Emerald => (10 + (foam >> 2), 110 + wave + foam, 65 + (wave >> 1) + (foam >> 1)),
            Self::Monochrome => {
                let luma = 35 + wave + foam;
                (luma, luma, luma)
            }
        };
        Pixel::rgb(clamp_u8(r), clamp_u8(g), clamp_u8(b))
    }
}
