# efi-fpdt-archaeologist

A bare-metal (`#![no_std]`, `#![no_main]`) **firmware boot-timeline profiler & microsecond performance archaeologist** written in Rust that parses **ACPI FPDT (Firmware Performance Data Table), `EFI_TIMESTAMP_PROTOCOL`, and UEFI Performance Protocol records**—rendering an interactive Chrome-tracing-style flamegraph of what EDK2 itself spent milliseconds doing before your `.efi` app even started!

## Concept & Vibes

Before `efi_main` runs, dozens of SEC, PEI, and DXE firmware drivers initialize PCI bridges, USB controllers, GOP displays, and ACPI tables—logging nanosecond timestamps into the ACPI **Firmware Performance Data Table (`FPDT`)** and `EFI_TIMESTAMP_PROTOCOL`. `efi-fpdt-archaeologist` excavates those live firmware performance records from RAM on boot and draws a zoomable, mouse-interactive **Flamegraph & Boot Waterfall** on GOP—letting you inspect which DXE drivers took the longest to boot QEMU and benchmark live `Timestamp::get_timestamp()` vs. `CNTVCT_EL0`/`RDTSC` drift!

### Design Rules & Anti-Goals
- **Real firmware self-telemetry:** Visualize actual EDK2 boot-phase durations (`SEC`, `PEI`, `DXE`, `BDS`) alongside live per-frame profiler spans from your own Rust code.
- **Anti-goals:** Not an OS `perf` profiler; keep everything self-contained in `#![no_std]` RAM tables.

## Key Features

- **ACPI `FPDT` & `EFI_TIMESTAMP_PROTOCOL` Harvester:** Walks `XSDT` for the `FPDT` signature (`Basic Boot Performance Table`) and queries `EFI_TIMESTAMP_PROTOCOL::get_properties` for hardware counter frequency and resolution.
- **Interactive Flamegraph & Span Timeline (`GOP` + `usb-tablet`):** Horizontal stacked timeline bars with click-to-zoom, hover duration tooltips (`µs` / `ms` / `% of boot`), and color-coded firmware phases.
- **Embedded Scoped Profiler (`ProfileScope`):** Reusable zero-allocation flamegraph recorder for `fb-ui` / `efi-shell` so any downstream app can drop in live frame-profiling bars.

## Design & Architecture Notes

- **QEMU Hardware & Flags (`edk2-stable202608`):** Works out of the box on both `aarch64` (`-M virt`) and `x86_64` (`-M q35`). `edk2-stable202608` (`ArmVirtPkg` + `ArmTransferListLib`) populates granular `FPDT` boot-performance records and `EFI_TIMESTAMP_PROTOCOL` properties on AArch64 out of the box.
- **Upstream Shell Pressure-Test (`fb-ui`):** Introduces reusable horizontal bar-chart / timeline-flamegraph layout primitives and `ProfileScope` instrumentation.
