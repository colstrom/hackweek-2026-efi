# ghost-drive-efi

A bare-metal (`#![no_std]`, `#![no_main]`) UEFI protocol driver written in Rust that installs a **brand-new virtual storage controller (`EFI_BLOCK_IO_PROTOCOL` + `EFI_DEVICE_PATH_PROTOCOL`)** into the firmware handle database—exposing a procedural, memory-backed FAT16/raw volume that subsequent bootloaders, UEFI Shells, or kernels actually see as a real physical hard drive.

## Concept

Instead of just *consuming* UEFI protocols, firmware applications can *publish* their own protocols into Boot Services (`InstallMultipleProtocolInterfaces`) and stay resident or chain-load another `.efi` binary! `ghost-drive-efi` synthesizes a virtual 4 MB disk entirely in `EfiBootServicesData` RAM, registers a custom Vendor `DevicePath` + `BlockIo` protocol on a fresh handle, dynamically generates a valid FAT16 filesystem containing procedural art/logs/easter-egg `.efi` tools on the fly, and then drops you into the UEFI Shell (or chain-boots a payload) where `fs1:` is your imaginary drive.

## Key Features

- **On-the-Fly Synthetic FAT16 Generator (`lib.rs`):** Zero-allocation virtual sector synthesizer that computes boot sectors (BPB), FAT tables, root directory entries, and file clusters dynamically whenever `BlockIo::read_blocks` is called—so reading `README.TXT` or `FORTUNE.TXT` on the virtual drive can return different content on every read!
- **Interactive Drive Workbench UI:** Before chain-booting, use GOP + `usb-tablet` to toggle virtual files, flip write-protection switches, watch live sector read/write LEDs blink, and inspect the generated FAT cluster map.
- **UEFI Shell & Chain-Boot Integration:** Launches `\EFI\BOOT\SHELL.EFI` (or any target binary) via `LoadImage` + `StartImage` while keeping the virtual `BlockIo` protocol alive in Boot Services memory so `map -r` discovers your phantom drive.
- **NVRAM Virtual Disk Persistence:** Optionally persists a small 4 KB writable scratch partition from the virtual drive into UEFI NVRAM across reboots.

## Design & Architecture Notes

- **C-ABI `BlockIo` Trampolines:** Implement `extern "efiapi"` callbacks for `Reset`, `ReadBlocks`, `WriteBlocks`, and `FlushBlocks` that validate `MediaId` and buffer alignment before delegating to the pure-Rust `VirtualDisk` struct in `lib.rs`.
- **Lifetime Management:** Because `StartImage` runs synchronously until the child image exits, stack- or `Box::leak`-allocated protocol structs remain valid for the entire duration of the child bootloader/shell, and can be cleanly uninstalled (`UninstallMultipleProtocolInterfaces`) on return.
- **Host Unit Testing:** Mount or parse the generated FAT16 byte stream in `cargo test --lib` to verify directory entries and cluster chains without needing QEMU.

## Acceptance Criteria

- [ ] Installs a valid `EFI_DEVICE_PATH_PROTOCOL` + `EFI_BLOCK_IO_PROTOCOL` pair onto a new UEFI handle and triggers `ConnectController`.
- [ ] Chain-loading the UEFI Shell (`Shell.efi`) discovers the new `fsX:` volume (`map -r`), lists virtual files (`ls`), and reads dynamically generated file contents (`cat`).
- [ ] Interactive pre-boot HUD lets the user configure virtual drive size, files, and dynamic-content mode before launching the child image.
- [ ] Cleanly uninstalls the virtual protocols upon child image exit without leaking handles or crashing firmware.
- [ ] Synthetic FAT16 BPB/cluster generator and sector read/write logic pass `cargo test --lib`.
