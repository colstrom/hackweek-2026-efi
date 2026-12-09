// src/input/command.rs

use crate::water::Palette;

/// Simulation-level state and physics commands handled directly by `WaterSim`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimCommand {
    Reset,
    TogglePause,
    ToggleShaderMode,
    AdjustSpeed(i32),
    SetPalette(Palette),
    CyclePalette,
    AdjustSeeds(isize),
}

/// Core session and UI overlay commands handled by `Session`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiCommand {
    Escape,
    ToggleHud,
    ToggleHelp,
    ToggleLights,
    ToggleRave,
    CycleTool,
    ToggleInvertScroll,
}

/// Platform/host-level commands bubbled up to UEFI or WASM adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostCommand {
    Quit,
    StepResolution(isize),
    CycleFrameCap,
    PersistInvertScroll(bool),
}

/// Unified semantic command emitted by keyboard bindings and interactive HUD controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputCommand {
    Sim(SimCommand),
    Ui(UiCommand),
    Host(HostCommand),
}

impl From<SimCommand> for InputCommand {
    fn from(cmd: SimCommand) -> Self {
        Self::Sim(cmd)
    }
}

impl From<UiCommand> for InputCommand {
    fn from(cmd: UiCommand) -> Self {
        Self::Ui(cmd)
    }
}

impl From<HostCommand> for InputCommand {
    fn from(cmd: HostCommand) -> Self {
        Self::Host(cmd)
    }
}
