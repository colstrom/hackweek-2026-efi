# acpi-theremin-efi

A bare-metal (`#![no_std]`, `#![no_main]`) gestural optical/HID synthesizer and **UEFI Boot Services Event-Loop (`Tpl` / `CreateEvent` / `SetTimer`)** playground written in Rust that turns `EFI_ABSOLUTE_POINTER_PROTOCOL` and `EFI_SIMPLE_TEXT_INPUT_EX_PROTOCOL` (modifier key chords, key-up/key-down events, LED states) into a dual-antenna polyphonic theremin and keyboard-LED light organ.

## Concept & Vibes

Most UEFI apps ignore `EFI_SIMPLE_TEXT_INPUT_EX_PROTOCOL`—which unlike basic `SimpleTextInput` exposes **actual key-release events, shift/ctrl/alt/meta modifier states, and physical keyboard LED control (`CapsLock`, `NumLock`, `ScrollLock` toggle state)**. `acpi-theremin-efi` turns your `usb-tablet` into a two-axis continuous pitch/volume theremin field on GOP while blinking physical keyboard lock LEDs (`EFI_KEY_TOGGLE_STATE`) in time with harmonic overtones, driving audio either via `virtio-sound` or raw serial MIDI.

### Design Rules & Anti-Goals
- **Continuous analog feel:** Smooth pitch glide (portamento) and vibrato modulated by `FrameClock` cycle-counter micro-deltas and `usb-tablet` velocity.
- **Anti-goals:** Not a rigid grid step-sequencer (`efi-tracker-rs`); everything is continuous frequency, phase modulation, and live interference fringes.

## Key Features

- **Pitch & Volume Antenna Field (`GOP` + `usb-tablet`):** Renders glowing interference ripples around two virtual brass antennas; horizontal distance controls pitch (`65 Hz..=2093 Hz`) with optional scale quantization (`Chromatic`, `Pentatonic`, `Theremin Free`), vertical distance controls amplitude and harmonic warmth.
- **`SimpleTextInputEx` Key-Up/Key-Down & LED Light Organ:** Uses `RegisterKeyNotify` callbacks to trigger chord drones on key-down, release on key-up, and pulse `NumLock`/`CapsLock`/`ScrollLock` toggle states on each beat.
- **Timer-Driven Audio Synthesis (`BootServices::set_timer`):** Uses a `1 ms` periodic `EVT_TIMER` callback at `TPL_CALLBACK` to refill PCM DMA frames cleanly decoupled from GOP rendering.
