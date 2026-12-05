// src/app/tool.rs

/// Active left-mouse pointer tool mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum PointerTool {
    #[default]
    Grab,
    Drop,
    Boat,
}

impl PointerTool {
    /// Cycle to the next pointer tool mode.
    pub(crate) fn next(self) -> Self {
        match self {
            Self::Grab => Self::Drop,
            Self::Drop => Self::Boat,
            Self::Boat => Self::Grab,
        }
    }

    /// Fixed 8-character label displayed on the top HUD bar.
    pub(crate) fn badge(self) -> &'static str {
        match self {
            Self::Grab => "LMB:GRAB",
            Self::Drop => "LMB:DROP",
            Self::Boat => "LMB:BOAT",
        }
    }
}
