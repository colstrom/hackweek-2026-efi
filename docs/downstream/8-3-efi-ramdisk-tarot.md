# efi-ramdisk-tarot

A bare-metal (`#![no_std]`, `#![no_main]`) procedural fortune-teller and **UEFI RamDisk (`EFI_RAM_DISK_PROTOCOL`) + ISO-9660/FAT image synthesizer** written in Rust that conjures hot-mounted virtual CD-ROM / floppy images into firmware memory on the fly—complete with custom bootable `.nsh` scripts and pixel-art tarot cards written onto dynamically registered block devices.

## Concept & Vibes

UEFI 2.6+ includes `EFI_RAM_DISK_PROTOCOL` (`RamDiskDxe`), which lets firmware register arbitrary ranges of physical RAM as first-class ACPI-backed virtual disks (`EfiVirtualDiskGuid` or `EfiVirtualCdGuid`) that EDK2 immediately mounts as `fs1:`, `fs2:`, etc. `efi-ramdisk-tarot` reads live entropy from `EFI_RNG_PROTOCOL` and `CNTVCT_EL0`/`RDTSC` to deal a 3-card procedural pixel-art Tarot spread on GOP—and simultaneously **materializes a brand-new RAM disk** containing your reading's personalized `PROPHECY.TXT`, an auto-generated `FORTUNE.NSH` UEFI Shell script, and a custom `.BMP` talisman image that remains mounted when you exit to the Shell!

### Design Rules & Anti-Goals
- **Tactile artifact generation:** Every reading leaves behind a real mounted filesystem (`fs1:\`) you can `cd` into and inspect in the UEFI Shell.
- **Anti-goals:** Avoid manually implementing `BlockIo` callbacks (`ghost-drive-efi` covers that)—let firmware's native `RamDiskDxe` + `PartitionDxe` + `FatDxe` stack mount the raw disk image you synthesize in RAM!

## Key Features

- **Zero-Allocation FAT12/FAT16 Image Formatter (`lib.rs`):** Synthesizes a valid `1.44 MB` floppy or `4 MB` superfloppy filesystem image inside an `EfiReservedMemoryType` / `EfiBootServicesData` page allocation and registers it via `RamDisk::register`.
- **Animated GOP Tarot Table (`usb-tablet`):** Shuffle, cut, and flip 22 procedurally generated Major Arcana pixel-art cards (`THE KERNEL`, `THE TRIPLE FAULT`, `THE POINTER`, `THE WATCHDOG`) with reversed-card inversions.
- **Persistent Post-Exit Mount:** Exits cleanly back to `Shell.efi` while leaving the newly conjured RAM disk mounted and listed in `map -r`.
