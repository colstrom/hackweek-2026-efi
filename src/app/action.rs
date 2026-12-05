// src/app/action.rs

use crate::voronoi_water::Palette;

/// Semantic user intents emitted by keyboard and HUD inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    Quit,
    Escape,
    Reset,
    TogglePause,
    ToggleHud,
    ToggleHelp,
    ToggleLights,
    ToggleRave,
    TogglePointerMode,
    ToggleShaderMode,
    ToggleInvertScroll,
    AdjustSpeed(i32),
    StepMode(isize),
    SetPalette(Palette),
    CyclePalette,
    AdjustSeeds(isize),
    CycleFrameCap,
}
