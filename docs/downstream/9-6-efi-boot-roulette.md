# efi-boot-roulette

A bare-metal (`#![no_std]`, `#![no_main]`) **procedural NVRAM Boot-Manager roulette & `BootNext` chain-loading orchestrator** written in Rust that manipulates **`BootOrder`, `Boot0000..BootFFFF` (`EFI_LOAD_OPTION`), `BootNext`, and `OsIndications`** in UEFI NVRAM—turning firmware's global boot manager into a carnival prize wheel that dynamically constructs device paths and chain-loads random downstream `.efi` toys across warm reboots!

## Concept & Vibes

Once you have 10–25 weird `.efi` binaries sitting on your EFI System Partition, how do you launch them? `efi-boot-roulette` builds valid binary `EFI_LOAD_OPTION` boot entries (`Attributes`, `FilePathListLength`, `Description`, `FilePathList` `MediaFilePath` TLV nodes) directly in `#![no_std]` Rust, scans `/EFI/TOYS/*.EFI` on the ESP, renders a physics-driven spinning **Carnival Prize Wheel** on GOP with `usb-tablet` spin-flicking and synthesized clicker ticks, writes the winning binary's `BootXXXX` index into NVRAM **`BootNext`**, and triggers a warm reboot (`ResetType::WARM`) so EDK2's own Boot Manager (`BdsDxe`) boots the chosen toy on the next cycle!

### Design Rules & Anti-Goals
- **100% spec-compliant `EFI_LOAD_OPTION` synthesis:** Construct genuine UEFI Device Path media nodes (`TYPE_MEDIA`, `SUBTYPE_FILE_PATH`) so firmware's native Boot Manager—not just `LoadImage`—executes the selected entry via `BootNext`.
- **Anti-goals:** Never overwrite `Boot0000` or destroy existing OS boot entries; allocate high sandbox entry numbers (`Boot0090..=Boot00FF`) and use one-shot `BootNext`.

## Key Features

- **Zero-Allocation `EFI_LOAD_OPTION` & `DevicePath` Builder (`lib.rs`):** Serializes valid UTF-16 descriptions and `EFI_DEVICE_PATH_PROTOCOL` file-path chains into NVRAM variables (`Boot009X` + `BootNext`).
- **Physics-Driven Spinning Prize Wheel (`GOP` + `usb-tablet`):** Drag and flick the wheel with `usb-tablet` (or press `Space`), complete with angular momentum, peg-clicker deceleration, particle confetti, and NVRAM play-count stats per toy.
- **Auto-Discovery of `/EFI/TOYS/*.EFI`:** Populates wheel wedges dynamically from whatever `.efi` binaries are currently installed on the ESP.

## Design & Architecture Notes

- **QEMU Hardware & Flags:** Works seamlessly with `OVMF_VARS.fd` / `AAVMF_VARS.fd`—watch EDK2's native boot manager honor `BootNext` across `ResetType::WARM`!
- **Upstream Shell Pressure-Test (`fb-ui` / `efi-shell`):** Completes the `DevicePath` read/write story (`sector-crawler-efi` decodes them; `efi-boot-roulette` encodes them) and acts as the playable "launcher hub" tying your entire catalog together.
