// src/app/action.rs

use crate::voronoi_water::Palette;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    Quit,
    Reset,
    TogglePause,
    ToggleHud,
    ToggleInvertScroll,
    AdjustSpeed(i32),
    StepMode(isize),
    SetPalette(Palette),
    CyclePalette,
    AdjustSeeds(isize),
    CycleFrameCap,
}
