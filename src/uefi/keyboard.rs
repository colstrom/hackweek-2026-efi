// src/uefi/keyboard.rs

use hackweek_2026_efi::input::HostCommand;
use hackweek_2026_efi::input::InputCommand;
use hackweek_2026_efi::input::SimCommand;
use hackweek_2026_efi::input::UiCommand;
use hackweek_2026_efi::water::Palette;
use uefi::proto::console::text::Key;
use uefi::proto::console::text::ScanCode;
use uefi::system;

fn map_key(key: Key) -> Option<InputCommand> {
    match key {
        Key::Special(ScanCode::ESCAPE) => Some(UiCommand::Escape.into()),
        Key::Printable(c) => match char::from(c) {
            'q' | 'Q' => Some(HostCommand::Quit.into()),
            'r' | 'R' => Some(SimCommand::Reset.into()),
            ' ' => Some(SimCommand::TogglePause.into()),
            'h' | 'H' => Some(UiCommand::ToggleHud.into()),
            '?' | '/' => Some(UiCommand::ToggleHelp.into()),
            'm' | 'M' => Some(SimCommand::ToggleShaderMode.into()),
            'g' | 'G' => Some(UiCommand::CycleTool.into()),
            'l' => Some(UiCommand::ToggleLights.into()),
            'L' => Some(UiCommand::ToggleRave.into()),
            'i' | 'I' => Some(UiCommand::ToggleInvertScroll.into()),
            'f' | 'F' => Some(HostCommand::CycleFrameCap.into()),
            '+' | '=' => Some(SimCommand::AdjustSpeed(1).into()),
            '-' => Some(SimCommand::AdjustSpeed(-1).into()),
            ']' => Some(HostCommand::StepResolution(1).into()),
            '[' => Some(HostCommand::StepResolution(-1).into()),
            '1' => Some(SimCommand::SetPalette(Palette::Ocean).into()),
            '2' => Some(SimCommand::SetPalette(Palette::Lava).into()),
            '3' => Some(SimCommand::SetPalette(Palette::Emerald).into()),
            '4' => Some(SimCommand::SetPalette(Palette::Monochrome).into()),
            'p' | 'P' => Some(SimCommand::CyclePalette.into()),
            ',' | '<' => Some(SimCommand::AdjustSeeds(-4).into()),
            '.' | '>' => Some(SimCommand::AdjustSeeds(4).into()),
            _ => None,
        },
        Key::Special(_) => None,
    }
}

/// Drain all pending keystrokes from UEFI `SimpleTextInput` and emit semantic `InputCommand`s.
pub(crate) fn poll(mut on_command: impl FnMut(InputCommand)) {
    system::with_stdin(|stdin| {
        while let Ok(Some(key)) = stdin.read_key() {
            if let Some(cmd) = map_key(key) {
                on_command(cmd);
            }
        }
    });
}
