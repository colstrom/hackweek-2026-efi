# sector-crawler-efi

A bare-metal (`#![no_std]`, `#![no_main]`) arcade territory-capture and dungeon-crawler game written in Rust that inspects **raw block devices (`EFI_BLOCK_IO_PROTOCOL`) and UEFI Device Paths (`EFI_DEVICE_PATH_PROTOCOL`)** to turn your actual disk partition layout into a playable level before an OS boots.

## Concept

Below every filesystem sits a flat array of Logical Block Addresses (`LBAs`). `sector-crawler-efi` enumerates all `BlockIo` handles in firmware, parses their binary TLV `DevicePath` nodes (PCI slot, VirtIO/NVMe controller, GPT partition UUID), and samples raw sectors across the drive—classifying zeroed space, FAT32 cluster chains, ELF/PE magic headers, and high-entropy data into distinct terrain biomes. You pilot a tiny cursor craft across your own storage media to map uncharted sectors and dodge "Bad Block" sentinels.

## Key Features

- **Read-Only Raw LBA Terrain Generator:** Safely reads sampled 512-byte blocks (`BlockIo::read_blocks` with `media.read_only()` respected) and computes Shannon entropy and magic-signature tags (`MZ`, `\x7fELF`, `FAT32`, `0x00`) to generate procedural dungeon rooms or Qix-style territory grids.
- **Binary `DevicePath` Decoder (`lib.rs`):** A zero-allocation parser walking raw UEFI Device Path TLV nodes (`Hardware`, `ACPI`, `Messaging`, `Media`, `End`) to render a visual map of the hardware bus tree leading to each drive.
- **Interactive Sector Inspector & Arcade Mode:** Switch between `EXPLORE` mode (hovering with `usb-tablet` previews a live hex/ASCII dump of the underlying disk sector) and `ARCADE` mode (clear empty sector clusters while avoiding patrolling read-head lasers).
- **NVRAM High-Score & Explored-Media Log:** Persists best sector-clear scores per media signature in UEFI NVRAM.

## Design & Architecture Notes

- **Strict Read-Only Safety:** Never invoke `write_blocks`—keep the entire storage adapter read-only so real or virtual ESP partitions can never be corrupted.
- **DMA Alignment Discipline:** `BlockIo` requires read buffers to be aligned to `media.io_align()` (often 512 or 4096 bytes). Allocate a single page-aligned `#[repr(align(4096))]` scratch buffer on the stack or via `BootServices::allocate_pages`.
- **QEMU Multi-Drive Testing:** Attach a secondary throwaway raw disk image (`-drive file=test.img,format=raw,if=none,id=d1 -device virtio-blk-pci,drive=d1`) alongside the ESP so you have rich multi-device paths to explore.

## Acceptance Criteria

- [ ] Enumerates all `EFI_BLOCK_IO_PROTOCOL` handles on boot and decodes their `EFI_DEVICE_PATH_PROTOCOL` node chains into human-readable bus paths.
- [ ] Samples raw sectors from the selected block device without modifying a single byte on disk.
- [ ] Generates a playable grid/level whose walls, open spaces, and bonus pickups reflect actual zeroed vs. populated sectors on the drive.
- [ ] Hovering over any tile in `EXPLORE` mode displays its LBA index, entropy score, and a 64-byte hex/ASCII preview.
- [ ] Device Path TLV parser and entropy classifier pass host unit tests (`cargo test --lib`) with zero `unsafe` blocks.


