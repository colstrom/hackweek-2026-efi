# efi-tape-deck

A bare-metal (`#![no_std]`, `#![no_main]`) tactile reel-to-reel magnetic tape recorder and raw SCSI Command Descriptor Block (`CDB`) workbench written in Rust that drives **`EFI_EXT_SCSI_PASS_THRU_PROTOCOL`** over `virtio-scsi-pci` to treat raw storage blocks like a physical 1970s tape transport before an OS boots.

## Concept & Vibes

Beneath UEFI's filesystem and `BlockIo` layers sits `EFI_EXT_SCSI_PASS_THRU_PROTOCOL`, allowing firmware code to construct raw binary SCSI CDB packets (`INQUIRY`, `READ CAPACITY(16)`, `READ(10)`, `WRITE(10)`, `SYNCHRONIZE CACHE`) and fire them directly at SCSI targets. `efi-tape-deck` turns a raw virtual SCSI disk image in QEMU into a linear, motorized reel-to-reel magnetic tape machine rendered on GOP: two counter-rotating aluminum tape reels spool proportionally to the current LBA head position, VU meters bounce to raw byte entropy as the tape plays forward/reverse, and physical transport buttons (`REW`, `PLAY`, `REC`, `FF`, `SPLICE`) fire real SCSI pass-through commands to record and play back pixel-art animations or bytebeat audio loops.

### Design Rules & Anti-Goals
- **Linear physicality:** No random-access file browser—you physically shuttle the tape head (`LBA 0..=MAX`) with inertia, acceleration, and audible/visual scrub feedback.
- **Anti-goals:** Never attach `ExtScsiPassThru` to your primary boot ESP; bind exclusively to a dedicated secondary SCSI target (`LUN 1`) so boot files stay untouched.

## Key Features

- **Bare-Metal SCSI CDB Packet Engine (`lib.rs`):** Zero-allocation big-endian marshaler for SCSI-3 CDBs (`INQUIRY 0x12`, `READ_10 0x28`, `WRITE_10 0x2A`) and Request Sense (`0x03`) error decoders submitted via `ExtScsiPassThru::pass_thru`.
- **Animated GOP Reel-to-Reel Deck (`usb-tablet` + Keyboard):** Two spinning tape reels whose radius dynamically transfers between supply and take-up spools based on head LBA, clickable transport buttons, a 7-segment LBA counter, and a live magnetic-flux waveform scope.
- **Record & Overdub Mode (`[REC]`):** Capture live `usb-tablet` drawings or procedural bytebeat synth frames directly onto sequential SCSI sectors on the virtual tape, then hit `REW` and `PLAY` to watch your recording play back off raw disk blocks.
- **NVRAM Tape Bookmark Marks:** Store 4 cue-point LBA markers in UEFI NVRAM so you can jump straight to favorite tape segments across reboots.

## Design & Architecture Notes

- **QEMU Hardware & Flags:** Add a dedicated VirtIO-SCSI controller and raw tape image to `justfile`:
  ```sh
  -device virtio-scsi-pci,id=scsi0 \
  -drive if=none,id=tape0,format=raw,file=target/dist/tape.img \
  -device scsi-hd,bus=scsi0.0,lun=1,drive=tape0
  ```
- **Firmware Traps & Edge Cases:**
  - `EFI_EXT_SCSI_PASS_THRU_SCSI_REQUEST_PACKET` requires `InDataBuffer` / `OutDataBuffer` to satisfy `mode.io_align` (typically 4 KB); use a `#[repr(align(4096))]` sector buffer.
  - Verify `INQUIRY` vendor/product strings (`"QEMU    QEMU HARDDISK"`) before allowing `WRITE(10)` commands as a safety interlock.
- **Upstream Shell Pressure-Test (`fb-ui` / `efi-shell`):** Exercises `fb-ui` rotated/circular reel rendering, 7-segment digit blitters, and `efi-shell` aligned DMA scratch buffers.

## Acceptance Criteria

- [ ] Enumerates `EFI_EXT_SCSI_PASS_THRU_PROTOCOL` targets, identifies the dedicated secondary SCSI LUN via `INQUIRY`, and reads capacity via `READ CAPACITY`.
- [ ] `PLAY`, `FF`, and `REW` transport controls smoothly animate spinning tape reels on GOP while streaming raw sectors via SCSI `READ(10)` CDBs.
- [ ] Arming `REC` writes live procedural frames/sketches onto sequential SCSI sectors via `WRITE(10)` and plays them back accurately after rewinding.
- [ ] Cue-point LBA bookmarks persist in UEFI NVRAM across QEMU restarts.
- [ ] SCSI CDB builders, Sense decoders, and reel-radius physics pass `cargo test --lib` with `#![deny(unsafe_code)]`.
