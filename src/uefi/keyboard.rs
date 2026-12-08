// src/uefi/keyboard.rs

use hackweek_2026_efi::input::Action;
use hackweek_2026_efi::water::Palette;
use uefi::proto::console::text::Key;
use uefi::proto::console::text::ScanCode;
use uefi::system;

fn map_key(key: Key) -> Option<Action> {
    match key {
        Key::Special(ScanCode::ESCAPE) => Some(Action::Escape),
        Key::Printable(c) => match char::from(c) {
            'q' | 'Q' => Some(Action::Quit),
            'r' | 'R' => Some(Action::Reset),
            ' ' => Some(Action::TogglePause),
            'h' | 'H' => Some(Action::ToggleHud),
            '?' | '/' => Some(Action::ToggleHelp),
            'm' | 'M' => Some(Action::ToggleShaderMode),
            'g' | 'G' => Some(Action::TogglePointerMode),
            'l' => Some(Action::ToggleLights),
            'L' => Some(Action::ToggleRave),
            'i' | 'I' => Some(Action::ToggleInvertScroll),
            'f' | 'F' => Some(Action::CycleFrameCap),
            '+' | '=' => Some(Action::AdjustSpeed(1)),
            '-' => Some(Action::AdjustSpeed(-1)),
            ']' => Some(Action::StepMode(1)),
            '[' => Some(Action::StepMode(-1)),
            '1' => Some(Action::SetPalette(Palette::Ocean)),
            '2' => Some(Action::SetPalette(Palette::Lava)),
            '3' => Some(Action::SetPalette(Palette::Emerald)),
            '4' => Some(Action::SetPalette(Palette::Monochrome)),
            'p' | 'P' => Some(Action::CyclePalette),
            ',' | '<' => Some(Action::AdjustSeeds(-4)),
            '.' | '>' => Some(Action::AdjustSeeds(4)),
            _ => None,
        },
        _ => None,
    }
}

/// Drain all pending keystrokes from UEFI `SimpleTextInput` and emit semantic `Action`s.
pub(crate) fn poll(mut on_action: impl FnMut(Action)) {
    system::with_stdin(|stdin| {
        while let Ok(Some(key)) = stdin.read_key() {
            if let Some(action) = map_key(key) {
                on_action(action);
            }
        }
    });
}
