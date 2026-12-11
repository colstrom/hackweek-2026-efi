# efi-tracker-rs

A bare-metal (`#![no_std]`, `#![no_main]`) 4-channel chiptune step-sequencer and synthesizer written in Rust that drives QEMU's **`virtio-sound` PCI device** directly from UEFI firmware to make beats before an OS ever boots.

## Concept

UEFI has protocols for graphics (`GOP`), networking (`SNP`), and USB (`UsbIo`), but **zero standard protocol for audio**. Making sound in UEFI requires writing a bare-metal hardware driver from scratch. `efi-tracker-rs` enumerates the PCI bus via `EFI_PCI_IO_PROTOCOL`, initializes a `virtio-sound` (`1AF4:1059`) device over Virtqueues, and streams real-time synthesized 16-bit PCM audio from a classic tracker UI.

## Key Features

- **Bare-Metal `virtio-sound` PCI Driver:** Discovers `virtio-sound` via `PciIo`, negotiates VirtIO 1.0+ feature bits, sets up control/event/TX Virtqueues using DMA-safe `BootServices::allocate_pages`, and configures a `48 kHz` stereo PCM output stream.
- **4-Channel `no_std` Chiptune Synth:** Real-time fixed-point oscillators (`Pulse/Square`, `Triangle`, `Sawtooth`, `LFSR Noise` for drums) with ADSR envelopes, arpeggios, and low-pass filtering mixed into ring-buffered PCM DMA frames.
- **Classic 16-Step Tracker Grid UI:** Interactive pattern editor rendered on GOP—click steps with `usb-tablet` or toggle notes with the keyboard, adjust BPM (`80..=180`), mute/solo channels, and watch a live oscilloscope waveform rendered at the top of the screen.
- **NVRAM Pattern Persistence:** Saves your custom 4-track beat patterns to UEFI NVRAM so your boot jingle survives reboots.

## Design & Architecture Notes

- **QEMU Hardware Flags:** Add `-audiodev coreaudio,id=snd0 -device virtio-sound-pci,audiodev=snd0` to your `justfile` QEMU invocation (works natively on macOS Apple Silicon).
- **DMA & Cache Coherency:** Allocate Virtqueue descriptor rings and PCM audio buffers via `PciIo::allocate_buffer` and map them with `PciIo::map` (`BusMasterCommonBuffer` / `BusMasterRead`) so DMA works cleanly on both `aarch64` and `x86_64`.
- **Decoupled Audio Refill:** Poll the VirtIO TX used-ring every frame inside the main loop (or via a `BootServices::create_event` periodic timer callback) to keep 2–3 small PCM buffers queued ahead without audio underruns.

## Acceptance Criteria

- [ ] Enumerates PCI devices in UEFI, locates `virtio-sound-pci`, and transitions the VirtIO device status to `DRIVER_OK`.
- [ ] Plays a continuous, glitch-free 4-channel synthesized loop out of macOS CoreAudio via QEMU before any OS loads.
- [ ] Interactive 16-step grid allows toggling drum and synth notes in real time using `usb-tablet` clicks or keyboard keys.
- [ ] Live oscilloscope visualizes the mixed PCM output buffer at 60 FPS on the GOP display.
- [ ] Custom patterns save to and load from UEFI NVRAM across QEMU restarts.
