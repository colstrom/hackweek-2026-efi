# nvme-polygraph-efi

A bare-metal (`#![no_std]`, `#![no_main]`) NVMe controller telemetry polygraph and latency-driven visual synthesizer written in Rust that injects raw **NVMe Admin & I/O Queue commands (`EFI_NVM_EXPRESS_PASS_THRU_PROTOCOL`)** directly into an emulated PCIe NVMe SSD before an OS boots.

## Concept & Vibes

Modern UEFI firmware talks to PCIe SSDs through `EFI_NVM_EXPRESS_PASS_THRU_PROTOCOL`, allowing privileged callers to submit raw 64-byte NVMe Submission Queue Entries (`Identify Controller`, `Get Log Page` for SMART/Health Information `LID 0x02`, `Flush`, `Read`) and inspect 16-byte Completion Queue results + microsecond completion latencies. `nvme-polygraph-efi` turns an emulated `-device nvme` drive into a live physiological polygraph on GOP: it continuously polls SMART thermal/wear/media-error log pages, fires controlled bursts of multi-namespace `Read` probes at varying queue depths, and plots real-time `CNTVCT_EL0`/`RDTSC` completion jitter as a multi-pen polygraph chart and generative harmonic grid.

### Design Rules & Anti-Goals
- **Strictly non-destructive probing:** Use only `Identify`, `Get Log Page`, `Flush`, and read-only `Read` commands on a dedicated scratch NVMe device—never `Format NVM` or `Write`.
- **Anti-goals:** Not a disk benchmarking suite; focus on turning hardware command latency and SMART telemetry into responsive visual/sonic patterns.

## Key Features

- **Bare-Metal NVMe Command Builder (`lib.rs`):** Zero-allocation 64-byte NVMe Submission Queue Entry (`SQE`) constructor and 512-byte SMART/Health (`LID 0x02`) + Identify Controller (`CNS 0x01`) binary decoders.
- **Cycle-Accurate Latency Polygraph:** Measures exact hardware cycle-counter latency per NVMe pass-through submission, rendering a scrolling 4-channel polygraph trace and latency histogram on GOP.
- **Interactive Probe Stress Controls (`usb-tablet` + Keyboard):** Adjust probe cadence, toggle `Flush` spikes, and inspect live SMART attributes (composite temperature, power cycles, host read commands, controller busy time) in a side panel.

## Design & Architecture Notes

- **QEMU Hardware & Flags:** Add a dedicated scratch NVMe controller in `justfile`:
  ```sh
  -drive if=none,id=nvme0,format=raw,file=target/dist/nvme-scratch.img \
  -device nvme,serial=DEADCAFEEFI01,drive=nvme0
  ```
- **Firmware Traps & Edge Cases:**
  - `EFI_NVM_EXPRESS_PASS_THRU_COMMAND_PACKET` requires `TransferBuffer` and `MetadataBuffer` to respect `mode.io_align` (4 KB page alignment); allocate a single `#[repr(align(4096))]` buffer.
  - Select the dedicated scratch NVMe controller by matching its `Identify Controller` serial number (`DEADCAFEEFI01`) before issuing I/O queue commands.
- **Upstream Shell Pressure-Test (`fb-ui` / `efi-shell`):** Stretches `fb-ui` with scrolling line-graph / polygraph rendering and `efi-shell` aligned DMA buffer helpers.

## Acceptance Criteria

- [ ] Enumerates `EFI_NVM_EXPRESS_PASS_THRU_PROTOCOL` handles, decodes `Identify Controller` model/serial strings, and parses `LID 0x02` SMART health pages.
- [ ] Submits periodic read-only NVMe I/O commands and measures per-command completion latency using the hardware cycle counter.
- [ ] Renders a smooth 60 FPS scrolling polygraph chart and SMART telemetry readout on GOP.
- [ ] Interactive controls allow adjusting probe frequency and triggering `Flush` spikes without stalling the UI.
- [ ] NVMe SQE constructors, SMART log parsers, and polygraph ring buffers pass `cargo test --lib` with `#![deny(unsafe_code)]`.
