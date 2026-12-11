# efi-disk-carver

A bare-metal (`#![no_std]`, `#![no_main]`) **forensic file-carving & unaligned byte-stream detective game** written in Rust that uses **`EFI_DISK_IO_PROTOCOL` & `EFI_DISK_IO2_PROTOCOL`** to stream arbitrary unaligned byte windows across raw block devices—hunting for deleted PNGs, ZIP headers, and hidden clue fragments scattered across unallocated disk slack space before an OS boots.

## Concept & Vibes

`EFI_BLOCK_IO_PROTOCOL` forces you to read whole 512/4096-byte aligned sectors. Sitting right above it in UEFI is `EFI_DISK_IO_PROTOCOL` (and asynchronous `EFI_DISK_IO2_PROTOCOL`), which lets firmware issue arbitrary byte-offset, arbitrary-length reads (`offset = 1337, len = 42`) while firmware transparently handles sector caching and read-modify-split alignment. `efi-disk-carver` turns a crafted forensic mystery disk image into a pre-boot detective thriller: sweep a "Magnetic Resonance Scanner" bar across raw partition gaps on GOP, detect magic-byte signatures (`\x89PNG`, `PK\x03\x04`, `OggS`, custom `CLUE!`), carve out embedded pixel-art evidence live in RAM, and piece together a culprit's timeline!

### Design Rules & Anti-Goals
- **Strictly read-only forensics:** Never mutate the mystery disk image; all carved artifacts live in bounded RAM buffers and NVRAM case notes.
- **Anti-goals:** Not a general-purpose `ext4`/`NTFS` filesystem driver; treat the media as a continuous raw byte stream hunted via magic-byte state machines.

## Key Features

- **Streaming Magic-Byte Carver (`lib.rs`):** Zero-allocation Aho-Corasick / finite-state signature scanner over `DiskIo::read_disk` sliding windows, carving out embedded BMP/indexed sprites and ASCII clues on the fly.
- **Live Entropy & Signature Sonar (`GOP` + `usb-tablet`):** Displays a high-resolution byte-entropy waveform of the disk; click any spike on the timeline to zoom into raw hex/ASCII bytes and trigger an instant carve.
- **NVRAM Detective Caseboard:** Saves discovered evidence tags and deduced passcodes to UEFI NVRAM across sessions.

## Design & Architecture Notes

- **QEMU Hardware & Flags:** Attach a generated mystery raw disk image (`-drive if=none,id=ev0,format=raw,file=target/dist/evidence.img -device virtio-blk-pci,drive=ev0`) built by a tiny `just` recipe that embeds hidden sprites and text fragments at prime byte offsets.
- **Upstream Shell Pressure-Test (`fb-ui` / `efi-shell`):** Exercises `fb-ui` hex-dump viewer widgets and `efi-shell` `DiskIo` / `DiskIo2` async token wrappers.
