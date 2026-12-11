# efi-uart-synth

A bare-metal (`#![no_std]`, `#![no_main]`) visual patchbay, generative sequencer, and physical-world telemetry deck written in Rust that turns **UEFI `EFI_SERIAL_IO_PROTOCOL`** into a live MIDI controller and host-bridge interface before an OS loads.

## Concept

UEFI exposes raw UART serial ports via `EFI_SERIAL_IO_PROTOCOL` (normally reserved for headless server consoles and kernel `earlyprintk` logs). Because QEMU can pipe `-serial` directly to a macOS PTY, Unix socket, or TCP port, `efi-uart-synth` turns firmware into a tactile, mouse-driven MIDI sequencer and hardware control surface—sending real-time `31,250` baud-compatible MIDI messages out of the VM to drive macOS CoreMIDI synths, physical hardware, or smart-home scripts.

## Key Features

- **Zero-Allocation MIDI & OSC-Lite Framing:** Emits standard 3-byte MIDI messages (`NoteOn`, `NoteOff`, `ControlChange` `0xB0`) over `SerialIo::write` while reading incoming serial telemetry bytes (`SerialIo::read`) without blocking.
- **Tactile GOP Control Surface:** Interactive 2D XY-pad (controlled via `usb-tablet`), 8 virtual rotary faders, and an euclidean rhythm generator rendered with crisp vector-style pixel primitives.
- **Bidirectional Host Telemetry:** Reads incoming serial packets from a tiny host-side Python/Rust bridge (e.g., MacBook CPU temperature, battery level, or local weather) and modulates the generative melody and visual waveform colors in real time.
- **NVRAM Patch Presets:** Stores 4 custom XY-pad CC mappings and euclidean step patterns in UEFI NVRAM.

## Design & Architecture Notes

- **Avoiding Logger Collision:** By default, `uefi::helpers::init()` attaches `log` output to `SerialIo` / `SimpleTextOutput`. Either claim a secondary UART handle (`-serial null -serial unix:/tmp/efi-midi.sock`) or disable the default serial logger so binary MIDI bytes aren't interleaved with ASCII log lines.
- **Non-Blocking Serial Reads:** Configure `SerialIo::set_attributes` with a minimal timeout (`1` microsecond) so polling incoming host telemetry never stalls the 60 FPS GOP render loop.
- **Deterministic Core:** Keep all euclidean rhythm math, MIDI byte encoding, and XY-pad hit-testing inside `#![no_std]` `lib.rs` so sequences can be unit-tested on the host.

## Acceptance Criteria

- [ ] Opens a dedicated `EFI_SERIAL_IO_PROTOCOL` handle in QEMU piped to a Unix domain socket on macOS.
- [ ] Moving and clicking the `usb-tablet` cursor across the GOP XY-pad streams valid MIDI `ControlChange` and `NoteOn`/`NoteOff` bytes to the host socket at 60 Hz.
- [ ] A companion host script bridges the Unix socket to macOS IAC Driver (CoreMIDI), producing live audio from GarageBand/Ableton/fluidsynth while QEMU sits in UEFI.
- [ ] Feeding mock sensor bytes back into the serial socket visibly alters the on-screen visualizer and harmonic scale.
- [ ] All MIDI framing and euclidean rhythm generators pass `cargo test --lib` with zero `unsafe` blocks.

