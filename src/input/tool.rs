// src/input/tool.rs

use strum::IntoStaticStr;
use strum::VariantArray;

/// Active left-mouse pointer tool mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, IntoStaticStr, VariantArray)]
pub enum PointerTool {
    #[default]
    #[strum(serialize = "LMB:GRAB")]
    Grab,
    #[strum(serialize = "LMB:DROP")]
    Drop,
    #[strum(serialize = "LMB:BOAT")]
    Boat,
}

impl PointerTool {
    /// Cycle to the next pointer tool mode.
    #[must_use = "returns the next pointer tool without mutating self"]
    #[expect(
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        reason = "VARIANTS.len() is non-zero and modulo guarantees valid index"
    )]
    pub const fn next(self) -> Self {
        let next = (self as usize).saturating_add(1) % Self::VARIANTS.len();
        Self::VARIANTS[next]
    }

    /// Fixed 8-character label displayed on the top HUD bar.
    pub fn badge(self) -> &'static str {
        self.into()
    }
}
