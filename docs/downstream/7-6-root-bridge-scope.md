# root-bridge-scope

A bare-metal (`#![no_std]`, `#![no_main]`) real-time hardware bus oscilloscope and memory-mapped I/O (`MMIO`) register sniffer written in Rust that uses **`EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL`** to sample live hardware status registers (xHCI USB frame counters, PL031/CMOS RTC ticks, VirtIO queue indices) at 60 FPS on GOP.

## Concept & Vibes

While `EFI_PCI_IO_PROTOCOL` restricts a driver to one device's BARs, `EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL` sits at the top of the PCI hierarchy—exposing raw `Mem.Read` / `Mem.Write` and `Io.Read` / `Io.Write` primitives across the entire host bridge aperture. `root-bridge-scope` turns this low-level chipset access into a 16-channel hardware logic analyzer and bit-flipping oscilloscope on GOP: lock onto safe, read-only hardware counters (such as the USB xHCI `MFINDEX` microframe counter ticking at 8 kHz, RTC seconds/subseconds, or VirtIO device status registers) and watch live square-wave bit traces scroll across the screen in real time as you move your `usb-tablet` or press keys!

### Design Rules & Anti-Goals
- **Curated safe-probe presets + read-only default:** Default all memory/port sweeps to `Read` operations on known-safe hardware counter registers so you never accidentally trigger a DMA reset or bus hang.
- **Anti-goals:** Never blindly write across arbitrary MMIO ranges; gate any register `Write` behind explicit single-bit toggle switches on vetted scratch/LED registers.

## Key Features

- **16-Channel Live Bit-Trace Oscilloscope (`lib.rs`):** Samples target 32-bit MMIO or I/O port words every frame and plots bits `0..=15` (or `16..=31`) as crisp, color-coded high/low logic analyzer waveforms on GOP.
- **Live USB xHCI Microframe & Input Jitter Snoop:** Points a probe at QEMU's `qemu-xhci` runtime `MFINDEX` register—letting you watch the 8 kHz USB frame clock tick and spike whenever you wiggle `usb-tablet` or tap `usb-kbd`.
- **Interactive Probe Preset Selector (`usb-tablet` + Keyboard):** Switch between architecture-aware hardware presets (`xHCI MFINDEX`, `RTC Clock Registers`, `PCI Config Header Sweep`, `Custom Watch Address`) and pause/zoom (`[Space]`, `[+]/[-]`) on captured bit transitions.

## Design & Architecture Notes

- **QEMU Hardware & Flags:** Works out of the box with your existing `justfile` (`qemu-xhci`, `virtio-gpu-pci`, `virtio-blk-pci` on both `aarch64` `virt` and `x86_64` `q35`).
- **Firmware Traps & Edge Cases:**
  - Some MMIO registers have read side effects (like clearing interrupt status bits on read). Discover active BAR base addresses dynamically via `PciIo::get_location` / BAR config headers and point `RootBridgeIo::mem.read` exclusively at side-effect-free counter/status registers (`MFINDEX` at `RuntimeBase + 0x00`).
  - Handle `aarch64` (pure MMIO, no legacy `0x0000..=0xFFFF` port I/O) vs. `x86_64` (MMIO + legacy CMOS RTC ports `0x70`/`0x71`) cleanly via `#[cfg(target_arch = ...)]` in the UEFI adapter.
- **Upstream Shell Pressure-Test (`fb-ui` / `efi-shell`):** Stretches `fb-ui` with multi-channel waveform plotters and `efi-shell` PCI BAR discovery helpers.

## Acceptance Criteria

- [ ] Locates `EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL` on boot and dynamically resolves safe hardware counter MMIO addresses (such as xHCI `MFINDEX`).
- [ ] Samples live 32-bit hardware registers every frame and renders a 16-channel scrolling logic-analyzer waveform at 60 FPS on GOP.
- [ ] Moving `usb-tablet` or pressing keys visibly correlates with live hardware register transitions on screen.
- [ ] Supports pausing (`[Space]`) and scrubbing captured waveform history with `usb-tablet`.
- [ ] Waveform ring buffers, edge-trigger detectors, and bit-trace renderers pass `cargo test --lib` with `#![deny(unsafe_code)]`.
