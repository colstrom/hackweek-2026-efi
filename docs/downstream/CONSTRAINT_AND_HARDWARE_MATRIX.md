# Architectural Constraints & Real-Hardware Survival Matrix

> *Companion to `INDEX.md` and `SPEC_AND_EDK2_AUDIT.md`: evaluates every project across Rust `#![no_std]` constraints (`alloc`, FPU/floats, `unsafe` surface, headless serial fallback, host testability, persistence topology) and real bare-metal survival—benchmarked against an **HP Z640 Workstation (Intel C612 / Xeon E5 v3/v4, BIOS `M60 v02.62`, NVIDIA Quadro K2200)**.*

---

## Column Key

* **`alloc` Profile:** `Zero-alloc` (stack/static buffers only) · `Boot-only` (startup discovery only, zero-alloc 60 FPS loop) · `Runtime` (dynamic heap during execution).
* **Math / FPU:** `Integer` (zero floats; immune to `x86_64-unknown-uefi` SSE/soft-float ABI issues) · `Fixed / Opt f32` (works with fixed-point LUTs or `libm`).
* **Display Mode:** `GOP Only` · `Dual (GOP + Text/Serial)` · `Headless Native` (`SimpleTextOutput` / `SerialIo`).
* **`unsafe` Surface:** `Core Safe` (`#![deny(unsafe_code)]` in `lib.rs`; standard `efi-shell` wrappers) · `FFI / DMA / Traps` (custom `#[repr(C)]` vtables, aligned DMA rings, or CPU exception vectors).
* **Host Testing:** `Snapshot` (100% deterministic unit/PPM tests on macOS) · `Mock + QEMU` (parsers test on host; device behavior needs QEMU) · `Timing / Perceptual` (audio/MIDI/jitter verified in QEMU).
* **Persistence:** `Stateless` · `NVRAM` · `ESP Disk` · `Multi-VM / Host`.
* **Real Hardware (`HP Z640`):** `High` (runs OOTB on Z640 + Quadro K2200) · `Mixed / Fallback` (works with fallback or BIOS toggle) · `QEMU-Only` (depends on VirtIO / `ivshmem` / omitted EDK2 DXEs).

---

## Domain 1: Framebuffer Toys, Pre-Boot Games & NVRAM Orchestration

| Project | `alloc` | Math | Display | `unsafe` | Host Test | Storage | Real HW (`HP Z640`) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`1-2-boot-ware-efi`** | Zero-alloc | Integer | GOP Only | Core Safe | Snapshot | NVRAM | **High** (needs `Canvas` stride; no PC speaker) |
| **`1-1-nvram-pet-efi`** | Zero-alloc | Integer | GOP Only | Core Safe | Snapshot | NVRAM | **High** (keep save `< 64B` for HP SPI flash) |
| **`1-4-melt-efi`** | Boot-only | Integer | GOP Only | Core Safe | Snapshot | Stateless | **High** (K2200 GOP `VideoToBuffer` works) |
| **`2-3-bios-zork-efi`** | Boot-only | Integer | Dual (GOP+Text) | FFI (HII) | Snapshot | NVRAM | **High** (Stage 1 renders in HP F10 skin!) |
| **`3-4-tty-wolf-efi`** | Zero-alloc | Fixed / Opt `f32` | Headless Native | Core Safe | Snapshot | Stateless | **High** (works on GOP & Z640 DB-9 COM1) |
| **`9-6-efi-boot-roulette`** | Boot-only | Fixed / Opt `f32` | GOP Only | Core Safe | Snapshot | NVRAM + ESP | **High** (HP BDS honors `BootNext` warm reset) |
| **`4-4-capsule-loop-efi`** | Boot-only | Integer | GOP Only | FFI (Capsule) | Mock + QEMU | DRAM Capsule | **Mixed** (HP locks unsigned/unsigned-OS capsules) |

---

## Domain 2: Firmware Tables, Memory Maps, Bus Introspection & Telemetry

| Project | `alloc` | Math | Display | `unsafe` | Host Test | Storage | Real HW (`HP Z640`) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`2-4-silicon-totem-efi`** | Boot-only | Fixed / Opt `f32` | GOP Only | FFI (EDID) | Snapshot | Stateless | **High** (reads real monitor EDID + Z640 SMBIOS) |
| **`8-4-efivar-git-log`** | Boot-only | Integer | GOP Only | Core Safe | Snapshot | NVRAM | **High** (inspects real HP NVRAM & RAM map) |
| **`7-6-root-bridge-scope`** | Zero-alloc | Integer | GOP Only | FFI (PCI) | Mock + QEMU | Stateless | **High** (C612 xHCI + legacy ports `0x70/0x71`) |
| **`5-4-efi-bus-poker`** | Zero-alloc | Integer | GOP Only | FFI (SMBus) | Mock + QEMU | NVRAM | **High** (real C612 SMBus + DDR4 RDIMM SPDs!) |
| **`3-1-sector-crawler-efi`** | Boot-only | Fixed / Opt `f32` | GOP Only | Core Safe | Snapshot | ESP / Disk | **High** (reads real SATA/NVMe blocks safely) |
| **`9-2-efi-disk-carver`** | Boot-only | Fixed / Opt `f32` | GOP Only | Core Safe | Snapshot | ESP / Disk | **High** (`DiskIo`/`DiskIo2` standard on HP) |
| **`3-2-silicon-terrarium-efi`** | Boot-only | Fixed / Opt `f32` | GOP Only | FFI (ACPI) | Snapshot | Stateless | **High** (rich Xeon MADT + C612 PCIe tree) |
| **`9-4-efi-fpdt-archaeologist`** | Boot-only | Integer | GOP Only | FFI (FPDT) | Mock + QEMU | Stateless | **Mixed** (HP `M60` may omit optional FPDT records) |
| **`0-3-debug-efi`** | Boot-only | Integer | Dual (GOP+Serial) | FFI / Traps | Mock + QEMU | NVRAM + ESP | **Mixed** (`W^X` / `CpuArch` hooks vary on OEM BIOS) |
| **`7-4-acpi-xray-efi`** | Runtime | Integer | GOP Only | FFI (ACPI) | Mock + QEMU | NVRAM | **High** (`AcpiTableDxe` SDT protocol standard) |

---

## Domain 3: Storage, Pass-Through Controllers, Self-Inspection & Protocol Providers

| Project | `alloc` | Math | Display | `unsafe` | Host Test | Storage | Real HW (`HP Z640`) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`8-7-efi-pe-quine-theater`** | Zero-alloc | Fixed / Opt `f32` | GOP Only | FFI (Self-RAM) | Snapshot | Stateless | **High** (read-only `.text` self-scan works) |
| **`4-1-efi-mitosis`** | Boot-only | Integer | GOP Only | Core Safe | Snapshot | ESP Disk | **High** (real FAT32 USB stick beats QEMU `fat:rw`) |
| **`8-3-efi-ramdisk-tarot`** | Boot-only | Integer | GOP Only | FFI (RamDisk) | Snapshot | RAM Disk | **Mixed** (Z640 `M60` supports UEFI 2.6 `RamDiskDxe`) |
| **`7-3-nvme-polygraph-efi`** | Boot-only | Integer | GOP Only | FFI / DMA | Mock + QEMU | NVMe PassThru | **High** (if M.2/PCIe NVMe SSD is installed) |
| **`6-4-efi-tape-deck`** | Boot-only | Fixed / Opt `f32` | GOP Only | FFI / DMA | Mock + QEMU | SCSI PassThru | **High** (bind strictly to a spare USB/SAS LUN) |
| **`5-2-ghost-drive-efi`** | Boot-only | Integer | GOP Only | FFI (Protocol) | Snapshot | RAM + NVRAM | **High** (`InstallMultipleProtocolInterfaces` standard) |
| **`6-6-shell-rpg-efi`** | Boot-only | Integer | Dual (Shell+GOP) | FFI (Shell) | Snapshot | NVRAM + ESP | **High** (boot `Shell.efi` from USB stick) |
| **`9-5-efi-driver-hijack`** | Runtime | Integer | GOP Only | FFI (Driver) | Mock + QEMU | Stateless | **High** (careful disconnecting Quadro GOP!) |

---

## Domain 4: Networking, Serial IP & Distributed Multi-VM Protocols

| Project | `alloc` | Math | Display | `unsafe` | Host Test | Storage | Real HW (`HP Z640`) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`5-1-efi-ether-forge`** | Boot-only | Integer | GOP Only | FFI (MNP) | Mock + QEMU | Multi-VM / LAN | **High** (if Intel I218-LM UNDI/MNP DXE enabled) |
| **`9-3-efi-pxe-cast`** | Boot-only | Integer | GOP Only | Core Safe | Mock + QEMU | Multi-VM / LAN | **High** (enable Network Stack / PXE in F10) |
| **`8-5-efi-serial-ppp-doom`** | Zero-alloc | Integer | Dual (GOP+Serial) | Core Safe | Mock + QEMU | Host Bridge | **High** (works over Z640 rear DB-9 COM1!) |
| **`6-2-efi-numbers-station`** | Boot-only | Fixed / Opt `f32` | GOP Only | FFI (UDP/DNS) | Mock + QEMU | Multi-VM / LAN | **High** (with UEFI network stack enabled) |
| **`2-1-efi-net-arcade`** | Boot-only | Integer | GOP Only | FFI (TCP/HTTP) | Mock + QEMU | Multi-VM / LAN | **High** (with UEFI network stack enabled) |
| **`7-1-efi-redfish-pong`** | Runtime | Integer | GOP Only | FFI (REST) | Mock + QEMU | Host Bridge | **QEMU-Only** (needs `no_std` JSON fallback on HP) |
| **`8-1-efi-vnc-parasite`** | Boot-only | Integer | Headless Bridge | FFI (`Blt` Hook) | Mock + QEMU | Host Bridge | **High** (keep trampoline in `.text`; enable NIC) |
| **`6-5-efi-tls-orrery`** | Runtime | Fixed / Opt `f32` | GOP Only | FFI (TLS) | Mock + QEMU | NVRAM + Net | **Mixed** (Z640 `TlsDxe` may lack modern TLS 1.3) |

---

## Domain 5: Cryptography, Security & Firmware HII / Localization

| Project | `alloc` | Math | Display | `unsafe` | Host Test | Storage | Real HW (`HP Z640`) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`1-5-nvram-vault-efi`** | Zero-alloc | Integer | GOP Only | Core Safe | Snapshot | NVRAM | **High** (keep `<= 4 KB` for HP SPI flash) |
| **`8-6-efi-unicode-collator`** | Zero-alloc | Integer | Dual (GOP+Text) | FFI (Collate) | Snapshot | Stateless | **High** (`UnicodeCollation2` required by FAT) |
| **`4-3-efi-lava-lamp`** | Zero-alloc | Fixed / Opt `f32` | GOP Only | Core Safe | Snapshot | NVRAM | **Mixed** (use `RDTSC` jitter + `no_std` SHA-256) |
| **`7-5-seal-of-quality-efi`** | Boot-only | Integer | GOP Only | FFI (PKCS7) | Snapshot | ESP Disk | **High** (`Pkcs7VerifyDxe` present in HP BIOS) |
| **`5-3-glyph-virus-efi`** | Boot-only | Integer | Dual (GOP+Text) | FFI (HII Font) | Snapshot | NVRAM | **Mixed** (HP custom setup engine may ignore HII) |
| **`7-2-efi-launch-key`** | Zero-alloc | Integer | GOP Only | FFI (USB CCID) | Mock + QEMU | Smart Card | **High** (via `UsbIo` CCID class `0x0B` reader) |
| **`4-2-tpm-hellraiser-efi`** | Zero-alloc | Fixed / Opt `f32` | GOP Only | Core Safe | Mock + QEMU | TPM + NVRAM | **High** (Z640 has discrete Infineon TPM 1.2/2.0!) |

---

## Domain 6: Audio, Emulation, CPU Traps & Simulation Engines

| Project | `alloc` | Math | Display | `unsafe` | Host Test | Storage | Real HW (`HP Z640`) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`2-2-efi-uart-synth`** | Zero-alloc | Integer | Dual (GOP+Serial) | Core Safe | Timing / Perceptual | NVRAM + MIDI | **High** (Z640 rear DB-9 COM1 -> USB MIDI) |
| **`6-3-efi-regex-golf`** | Zero-alloc | Fixed / Opt `f32` | GOP Only | FFI (Regex) | Snapshot | NVRAM | **QEMU-Only** (needs `no_std` regex fallback on HP) |
| **`8-2-acpi-theremin-efi`** | Zero-alloc | Fixed / Opt `f32` | GOP Only | Core Safe | Timing / Perceptual | Stateless | **Mixed** (`InputEx` LEDs work; no `virtio-sound`) |
| **`1-3-efi-march-rs`** | Zero-alloc | Fixed / Opt `f32` | GOP Only | FFI (`MpServices`) | Snapshot | Stateless | **High** (blazing fast across Z640 Xeon cores!) |
| **`0-1-sg1000-efi`** | Zero-alloc | Integer | GOP Only | Core Safe | Snapshot | ESP + NVRAM | **High** (USB boot-kbd + Quadro K2200 GOP) |
| **`1-6-efi-tracker-rs`** | Zero-alloc | Integer | GOP Only | FFI / DMA | Timing / Perceptual | NVRAM | **QEMU-Only** (`virtio-sound-pci` is virtual) |
| **`9-1-efi-virtgpu-blitter`** | Zero-alloc | Integer | GOP Only | FFI / DMA | Mock + QEMU | Stateless | **QEMU-Only** (`virtio-gpu-pci` is virtual) |
| **`3-3-fault-synth-efi`** | Zero-alloc | Integer | GOP Only | FFI / Traps | Mock + QEMU | NVRAM | **Mixed** (HP BIOS may lock IDT/`CpuArch` hooks) |
| **`0-0-efi-gameshark`** | Zero-alloc | Integer | GOP Only | FFI (PCI BAR) | Mock + QEMU | Multi-VM / NVRAM | **QEMU-Only** (`ivshmem-plain` is virtual) |
| **`6-1-mmu-pinball-efi`** | Zero-alloc | Integer | GOP Only | FFI / MMU | Mock + QEMU | NVRAM | **Mixed** (needs `CR3` page-walk fallback on HP) |
| **`0-2-backplane-efi`** | Runtime | Integer (`f32` opt) | GOP Only | Core Safe | Snapshot | ESP Disk | **High** (boots cleanly off USB FAT32 stick) |

---

## HP Z640 (`M60 v02.62`) + Quadro K2200 Bare-Metal Sanity Checklist

1. **GOP Stride (`pixels_per_scan_line`):** NVIDIA Maxwell (`GM107`) VBIOS GOP frequently pads row stride beyond `horizontal_resolution` at `1080p`/`1440p`. Always use `Canvas` stride arithmetic or `gop.blt(BufferToVideo)` rather than assuming `stride == width`.
2. **Firmware Settings (`F10` Computer Setup):**
   * Disable **Secure Boot** (or enroll your own test `db` key) when booting unsigned `.efi` binaries from USB.
   * Enable **UEFI Network Stack / PXE** (`Intel I218-LM`) if testing Domain 4 networking projects (`5-1`, `9-3`, `6-2`, `2-1`, `8-1`).
   * Verify **TPM Device** state (`TPM 2.0` mode) before testing `4-2-tpm-hellraiser-efi` (and touch only debug `PCR 16`!).
3. **NVRAM Hygiene:** HP's SPI flash variable store enforces strict space quotas—cap any persistent NVRAM payload to `<= 4 KB`, flush only on explicit user actions, and keep larger saves on a USB FAT32 stick (`SimpleFileSystem`).
