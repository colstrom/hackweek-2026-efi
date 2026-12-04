// src/voronoi_water/palette.rs

use uefi::proto::console::gop::BltPixel;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum Palette {
    #[default]
    Ocean,
    Lava,
    Emerald,
    Monochrome,
}

impl Palette {
    pub(crate) fn next(self) -> Self {
        match self {
            Self::Ocean => Self::Lava,
            Self::Lava => Self::Emerald,
            Self::Emerald => Self::Monochrome,
            Self::Monochrome => Self::Ocean,
        }
    }

    #[inline]
    pub(crate) fn shade(self, wave: i32, foam: i32) -> BltPixel {
        let (r, g, b) = match self {
            Self::Ocean => (10 + (foam >> 1), 65 + wave + foam, 140 + wave + foam),
            Self::Lava => (130 + wave + foam, 25 + (wave >> 1) + (foam >> 1), 10 + (foam >> 3)),
            Self::Emerald => (10 + (foam >> 2), 110 + wave + foam, 65 + (wave >> 1) + (foam >> 1)),
            Self::Monochrome => {
                let luma = 35 + wave + foam;
                (luma, luma, luma)
            }
        };
        BltPixel::new(r.min(255) as u8, g.min(255) as u8, b.min(255) as u8)
    }
}
