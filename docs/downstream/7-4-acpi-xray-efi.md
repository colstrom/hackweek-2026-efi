# acpi-xray-efi

A bare-metal (`#![no_std]`, `#![no_main]`) interactive motherboard namespace tree and AML (ACPI Machine Language) bytecode inspector written in Rust that uses **`EFI_ACPI_SDT_PROTOCOL`** to traverse live firmware ACPI device objects (`\_SB`, `_HID`, `_UID`, `_STA`, `_CRS`) and visualize hardware power states on GOP before the OS kernel's AML interpreter ever runs.

## Concept & Vibes

Before Linux or macOS boots, UEFI exposes `EFI_ACPI_SDT_PROTOCOL`, which lets firmware inspect individual ACPI tables (`DSDT`, `SSDT`) and walk the hierarchical ACPI object tree via `GetChild` and `GetOption`. `acpi-xray-efi` turns your virtual motherboard's hidden ACPI namespace into an interactive, mouse-driven "Circuit X-Ray" on GOP: expand `\_SB` (System Bus) nodes with `usb-tablet`, inspect raw AML opcodes in a side hex/disassembly pane, and watch live `_STA` (Device Status: Present, Enabled, Visible, Functioning) badges light up across every virtual controller in QEMU.

### Design Rules & Anti-Goals
- **Read-only namespace introspection:** Walk and inspect live AML objects safely without mutating DSDT tables handed to the OS.
- **Anti-goals:** Not a full Turing-complete AML bytecode interpreter; focus on structural namespace traversal, `_HID`/`_CID` device ID decoding, and raw AML opcode visualization.

## Key Features

- **Hierarchical `EFI_ACPI_SDT_PROTOCOL` Tree Walker:** Opens the `DSDT`/`SSDT` root handles and traverses child ACPI objects lazily as you expand nodes in the UI.
- **Interactive Tree & AML Hex/Opcode Viewer (`usb-tablet` + Keyboard):** Clickable collapsible tree on the left, live AML byte-pattern visualizer and `_HID` hardware ID lookup (`PNP0A08` PCIe Root, `ACPI0007` Processor, `LNRO0005` VirtIO) on the right.
- **ACPI Table Checksum & Revision Audit:** Lists all installed ACPI tables (`FACP`, `APIC`/`MADT`, `MCFG`, `GTDT`, `SPCR`) with live checksum verification badges and NVRAM bookmarks for favorite device paths.

## Design & Architecture Notes

- **QEMU Hardware & Flags:** Works out of the box on both `aarch64` (`-M virt`, rich GTDT/MADT/DSDT tables) and `x86_64` (`-M q35`, rich PCI/HPET/DSDT tables).
- **Firmware Traps & Edge Cases:**
  - Always close opened `EFI_ACPI_HANDLE` handles via `Sdt::close` when collapsing nodes or exiting so internal DXE handle pools don't exhaust.
  - Include a static `DSDT` sample byte slice in `lib.rs` so AML header parsing and `_HID` decoding can be thoroughly unit-tested on the host (`cargo test --lib`).
- **Upstream Shell Pressure-Test (`fb-ui` / `efi-shell`):** Stretches `fb-ui` with scrollable tree-view widgets, clip-rect viewports, and split-pane layouts.

## Acceptance Criteria

- [ ] Locates `EFI_ACPI_SDT_PROTOCOL` on boot, enumerates installed ACPI tables (`DSDT`, `MADT`, `MCFG`, etc.), and verifies table checksums.
- [ ] Walks the live `\_SB` ACPI namespace tree interactively on GOP using `usb-tablet` clicks or keyboard arrow navigation.
- [ ] Selecting any ACPI node displays its raw AML bytes, decoded `_HID` / `_UID` strings, and `_STA` status flags.
- [ ] Properly closes all `EFI_ACPI_HANDLE` references on navigation and clean exit (`[Q]`).
- [ ] ACPI SDT header parsers, `_HID` EISA ID decoders, and tree-layout state pass `cargo test --lib` with `#![deny(unsafe_code)]`.
