# efivar-git-log

A bare-metal (`#![no_std]`, `#![no_main]`) **NVRAM archaeology museum and firmware memory-map cartographer** written in Rust that enumerates **every single UEFI NVRAM variable across all vendor GUIDs (`GetNextVariableName`)** alongside the physical **`EFI_MEMORY_DESCRIPTOR` map (`GetMemoryMap`)**, turning your motherboard's hidden firmware state into an interactive zoomable city-block map and diff engine.

## Concept & Vibes

Even on a fresh QEMU boot, EDK2 stores dozens of cryptic NVRAM variables (`BootOrder`, `Boot0000`, `ConIn`, `ConOut`, `PlatformLang`, `MemoryTypeInformation`, `certdb`, `VarErrorFlag`) and fragments physical RAM into hundreds of `EfiBootServicesCode`, `EfiRuntimeServicesData`, `EfiACPIMemoryNVS`, and `EfiConventionalMemory` regions. `efivar-git-log` visualizes the entire physical address space as a color-coded Hilbert-curve or treemap "Firmware City" on GOP—while letting you browse, hex-inspect, decode `EFI_LOAD_OPTION` boot entries, and diff NVRAM mutations across reboots!

### Design Rules & Anti-Goals
- **Read-only inspection by default:** Never delete or mutate system `BootOrder` or `ConOut` variables unless explicitly toggling a user sandbox variable.
- **Anti-goals:** Not a dry `dmpstore` text dump; every memory descriptor and NVRAM variable is spatial, clickable, and visually proportional to its byte footprint.

## Key Features

- **Full NVRAM Namespace Crawler (`runtime::variable_keys`):** Walks `GetNextVariableName` across all vendor GUIDs, categorizing `GLOBAL_VARIABLE`, `IMAGE_SECURITY_DATABASE`, and custom app GUIDs, and decoding binary `BootXXXX` (`EFI_LOAD_OPTION`) device paths.
- **Interactive Physical `GetMemoryMap` Treemap (`usb-tablet`):** Renders physical RAM regions proportional to page count (`4 KB` pages), letting you hover over firmware DXE driver islands, ACPI NVS blocks, and MMIO apertures.
- **Cross-Boot NVRAM Snapshot Diff:** Compresses a manifest of variable names, sizes, and CRC32 hashes into its own NVRAM variable so on the next boot it highlights every variable that was created, resized, or modified since last power-on.
