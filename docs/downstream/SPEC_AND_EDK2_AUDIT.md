# UEFI Specification, EDK2 Availability & QEMU Hardware Audit

> *Companion to `INDEX.md`: maps every project in the 36-entry catalog to exact UEFI / PI / Shell specification sections, stock `edk2-stable202608` (`ArmVirtQemu` vs. `OvmfPkg`) DXE availability, upstream `.inf` driver paths, QEMU `11.2.0` device emulation, and Rust `uefi` / `uefi-raw` crate support.*

---

## Status Legend

* **OOTB (Both):** DXE driver is compiled into stock `edk2-aarch64-code.fd` (`ArmVirtQemu`) and `edk2-x86_64-code.fd` (`OvmfPkg`) by default.
* **OOTB (`x86_64` only) / Upstream `.inf` (`aarch64`):** Included in `OvmfPkg` by default, or exists in upstream EDK2 (`MdeModulePkg` / `RedfishPkg` / `SecurityPkg` / `NetworkPkg`) and requires adding one `.inf` line to `ArmVirtQemu.dsc` / `.fdf` (or runtime fallback).
* **Requires `-D` Build Flag:** Present in `ArmVirtQemu.dsc` / `OvmfPkg*.dsc` behind a compile-time flag (e.g., `-D TPM2_ENABLE=TRUE`, `-D NETWORK_TLS_ENABLE=TRUE`, `-D REDFISH_ENABLE=TRUE`)—check stock QEMU `.fd` build flags at runtime via `locate_handle_buffer` / `get_handle_for_protocol`.
* **Custom Driver / Raw MMIO:** Protocol is absent on virtual platforms (e.g., no SMBus controller on `ArmVirtQemu`) or bypassed intentionally via `PciIo` / `RootBridgeIo`.

---

## Quick-Reference Summary Matrix

| Project | Domain | Stock `ArmVirtQemu` (`aarch64`) | Stock `OvmfPkg` (`x86_64`) | Rust `uefi` / `uefi-raw` Coverage | Key Caveat / Setup Requirement |
| :--- | :---: | :--- | :--- | :--- | :--- |
| **`1-2-boot-ware-efi`** | 1 | **OOTB** | **OOTB** | `uefi` high-level | PC speaker audio is `x86_64` (`q35`) only |
| **`1-1-nvram-pet-efi`** | 1 | **OOTB** | **OOTB** | `uefi` high-level | Requires writable `pflash` vars; test with `-rtc base=...` |
| **`1-4-melt-efi`** | 1 | **OOTB** | **OOTB** | `uefi` high-level | `VirtioGpuDxe` shadow FB makes `VideoToBuffer` fast |
| **`2-3-bios-zork-efi`** | 1 | **OOTB** | **OOTB** | `uefi-raw` + custom IFR | `ArmVirtQemu` defaults text mode to `100x31` vs `80x25` |
| **`3-4-tty-wolf-efi`** | 1 | **OOTB** | **OOTB** | `uefi` high-level | `TerminalDxe` strips bright BG bits (`'▀'`/`'▄'` swap needed) |
| **`9-6-efi-boot-roulette`** | 1 | **OOTB** | **OOTB** | `uefi` DP + custom header | `BdsDxe` honors `BootNext` across `ResetType::WARM` |
| **`4-4-capsule-loop-efi`** | 1 | **Limited / Test** | **OOTB** | `uefi` + `uefi-raw` | `ArmVirtQemu` PSCI `SYSTEM_RESET` may wipe DRAM; `q35` works |
| **`2-4-silicon-totem-efi`** | 2 | **OOTB** | **OOTB** | `uefi-raw` + custom parse | Pass `edid=on` on `virtio-gpu-pci` |
| **`8-4-efivar-git-log`** | 2 | **OOTB** | **OOTB** | `uefi` high-level | Read-only system variables by default |
| **`7-6-root-bridge-scope`** | 2 | **OOTB** (MMIO) | **OOTB** (MMIO+IO) | `uefi-raw` | Legacy `Io.Read` port space is `x86_64` only |
| **`5-4-efi-bus-poker`** | 2 | **Fallback MMIO** | **OOTB** (SMBus) | `uefi` + custom FFI | No SMBus on `ArmVirtQemu`; fallback to PCI/PL031 MMIO |
| **`3-1-sector-crawler-efi`** | 2 | **OOTB** | **OOTB** | `uefi` high-level | Align read buffers to `media.io_align()` |
| **`9-2-efi-disk-carver`** | 2 | **OOTB** | **OOTB** | `uefi` high-level | Attach secondary raw `evidence.img` disk |
| **`3-2-silicon-terrarium-efi`** | 2 | **OOTB** | **OOTB** | `uefi` + custom ACPI | `MADT` uses `GICC`/`GICD` on `aarch64` vs `APIC` on `x86_64` |
| **`9-4-efi-fpdt-archaeologist`** | 2 | **OOTB** (`202608`) | **OOTB** | Custom `#[repr(C)]` FFI | Granular `ArmVirtPkg` FPDT records in `202608` |
| **`0-3-debug-efi`** | 2 | **OOTB** (`CpuArch`) | **OOTB** | `uefi-raw` + custom FFI | Clear `EFI_MEMORY_XP \| RO` on scratch page; use `CpuArch` on ARM |
| **`7-4-acpi-xray-efi`** | 2 | **OOTB** | **OOTB** | `uefi-raw` + custom FFI | Close opened `EFI_ACPI_HANDLE`s on collapse/exit |
| **`8-7-efi-pe-quine-theater`** | 3 | **OOTB** | **OOTB** | `uefi` + custom PE parse | Read strictly within PE section bounds (`W^X` gaps) |
| **`4-1-efi-mitosis`** | 3 | **OOTB** | **OOTB** | `uefi` high-level | Use raw FAT32 `esp.img` (avoid QEMU `fat:rw:` writes) |
| **`8-3-efi-ramdisk-tarot`** | 3 | **OOTB** | **OOTB** | `uefi` + `uefi-raw` | Add `-device virtio-rng-pci` for `EFI_RNG_PROTOCOL` |
| **`7-3-nvme-polygraph-efi`** | 3 | **OOTB** | **OOTB** | `uefi-raw` + custom SQE | Attach `-device nvme,serial=DEADCAFEEFI01` |
| **`6-4-efi-tape-deck`** | 3 | **OOTB** | **OOTB** | `uefi-raw` + custom CDB | Attach `-device virtio-scsi-pci` + `scsi-hd` LUN 1 |
| **`5-2-ghost-drive-efi`** | 3 | **OOTB** | **OOTB** | `uefi` + `uefi-raw` | Call `ConnectController` so `FatDxe` mounts `fsX:` |
| **`6-6-shell-rpg-efi`** | 3 | **OOTB** (`Shell`) | **OOTB** (`Shell`) | `uefi-raw` + custom FFI | Load as `UEFI_DRIVER` or chain-load `Shell.efi` |
| **`9-5-efi-driver-hijack`** | 3 | **OOTB** | **OOTB** | `uefi` + `uefi-raw` | Always implement clean `DriverBinding::stop` |
| **`5-1-efi-ether-forge`** | 4 | **OOTB** | **OOTB** | `uefi-raw` | Use `MNP` over `SNP` to avoid exclusive lock conflicts |
| **`9-3-efi-pxe-cast`** | 4 | **OOTB** | **OOTB** | `uefi` high-level | QEMU `-netdev user,tftp=...` provides built-in TFTP |
| **`8-5-efi-serial-ppp-doom`** | 4 | **OOTB** | **OOTB** | `uefi` high-level | Use 2nd `-serial` port to avoid `log` output collision |
| **`6-2-efi-numbers-station`** | 4 | **OOTB** | **OOTB** | `uefi-raw` | Use `-netdev socket,mcast=230.0.0.1:1234` |
| **`2-1-efi-net-arcade`** | 4 | **OOTB** | **OOTB** | `uefi-raw` | Use `-netdev socket,listen` / `connect` for 2-VM link |
| **`7-1-efi-redfish-pong`** | 4 | **Upstream `.inf`** | **Upstream `.inf`** | Custom `#[repr(C)]` FFI | `RestJsonStructureDxe` off by default; keep `no_std` fallback |
| **`8-1-efi-vnc-parasite`** | 4 | **OOTB** | **OOTB** | `uefi-raw` | Keep `Blt` trampoline in `.text` (`W^X` forbids code in data) |
| **`6-5-efi-tls-orrery`** | 4 | **OOTB** (Verify) | **OOTB** (Verify) | `uefi-raw` | Backed by OpenSSL 3.5.1 in `202608`; set `EFI_TLS_VERIFY_NONE` |
| **`1-5-nvram-vault-efi`** | 5 | **OOTB** | **OOTB** | `uefi` high-level | Cap vault size (<= 4 KB) for SPI flash quota limits |
| **`8-6-efi-unicode-collator`** | 5 | **OOTB** | **OOTB** | `uefi-raw` | Stock QEMU only links `EnglishDxe` (`"en"`) |
| **`4-3-efi-lava-lamp`** | 5 | **OOTB** (`Rng`) | **OOTB** (`Rng`) | `uefi` + fallback SHA-256 | `Hash2Dxe` omitted on `ArmVirtQemu`; use `no_std` SHA-256 |
| **`7-5-seal-of-quality-efi`** | 5 | **OOTB** (Verify) | **OOTB** (Verify) | Custom `#[repr(C)]` FFI | Requires `SECURE_BOOT_ENABLE=TRUE` (on in QEMU prebuilts) |
| **`5-3-glyph-virus-efi`** | 5 | **OOTB** | **OOTB** | `uefi-raw` + custom pack | `EFI_NARROW_GLYPH` is 22 bytes (`[u8; 19]` + attrs) |
| **`7-2-efi-launch-key`** | 5 | **Upstream `.inf`** | **Upstream `.inf`** | `uefi::proto::usb::UsbIo` | `UsbSmartCardReaderDxe` omitted; drive CCID via `UsbIo` |
| **`4-2-tpm-hellraiser-efi`** | 5 | **OOTB** (`swtpm`) | **OOTB** (`swtpm`) | `uefi` high-level | Use `-device tpm-tis-device` (ARM) vs `tpm-tis` (x86) |
| **`2-2-efi-uart-synth`** | 6 | **OOTB** | **OOTB** | `uefi` high-level | Pipe 2nd `-serial` to Unix socket for macOS CoreMIDI |
| **`6-3-efi-regex-golf`** | 6 | **Upstream `.inf`** | **Upstream `.inf`** | Custom `#[repr(C)]` FFI | `RegularExpressionDxe` omitted; keep `no_std` fallback |
| **`8-2-acpi-theremin-efi`** | 6 | **OOTB** | **OOTB** | `uefi` + `uefi-raw` | Uses `InputEx::SetState` for physical keyboard LEDs |
| **`1-3-efi-march-rs`** | 6 | **OOTB** | **OOTB** | `uefi` high-level | Pass `-smp 4` to QEMU; never call Boot Services from APs |
| **`0-1-sg1000-efi`** | 6 | **OOTB** | **OOTB** | `uefi` high-level | Disarm watchdog (`set_watchdog_timer(0, ...)`) on boot |
| **`1-6-efi-tracker-rs`** | 6 | **Custom Driver** | **Custom Driver** | `uefi::proto::pci::PciIo` | `-audiodev coreaudio,id=snd0 -device virtio-sound-pci` |
| **`9-1-efi-virtgpu-blitter`** | 6 | **Custom Driver** | **Custom Driver** | `uefi` `PciIo` + disconnect | `DisconnectController` `VirtioGpuDxe` before claiming BARs |
| **`3-3-fault-synth-efi`** | 6 | **OOTB** (`CpuArch`) | **OOTB** | Custom `#[repr(C)]` FFI | Hook `EFI_CPU_ARCH_PROTOCOL` (`DebugSupport` is x86-only) |
| **`0-0-efi-gameshark`** | 6 | **OOTB** | **OOTB** | `uefi::proto::pci::PciIo` | Shared `-object memory-backend-file` + `ivshmem-plain` |
| **`6-1-mmu-pinball-efi`** | 6 | **OOTB** (`202608`) | **OOTB** | `uefi-raw` + custom FFI | `MemoryAttributeProtocol` + `CpuArchProtocol` on both |
| **`0-2-backplane-efi`** | 6 | **OOTB** | **OOTB** | `uefi` high-level | Use raw `esp.img` for `DocumentStore` writes |

---

## Domain 1: Framebuffer Toys, Pre-Boot Games & NVRAM Orchestration

### `1-2-boot-ware-efi`
* **UEFI Spec:** §12.9 (`EFI_GRAPHICS_OUTPUT_PROTOCOL`), §12.5 (`EFI_SIMPLE_POINTER_PROTOCOL`), §17.2 (`EFI_USB_IO_PROTOCOL`), §8.2 (`GetVariable` / `SetVariable`).
* **EDK2 Availability:** **OOTB (Both).** `GraphicsDxe`, `UsbBusDxe`, `UsbMouseAbsolutePointerDxe`, and `VariableRuntimeDxe` are standard in both `ArmVirtQemu` and `OvmfPkg`.
* **QEMU Hardware:** `-device virtio-gpu-pci -device qemu-xhci -device usb-tablet -device usb-kbd`. Optional PC speaker audio (`-machine pcspk-audiodev=snd0`, ports `0x61`/`0x42`) is **`x86_64` (`q35`) only** (`-M virt` has no PIT/8254 speaker).
* **Rust Crate Coverage:** Full high-level wrappers in `uefi` (`proto::console::gop`, `proto::usb`, `runtime`).

### `1-1-nvram-pet-efi`
* **UEFI Spec:** §8.3 (`GetTime` RTC), §8.2 (`GetVariable` / `SetVariable` with `NON_VOLATILE`), §8.5.1 (`ResetSystem`), §12.9 (`GOP`).
* **EDK2 Availability:** **OOTB (Both).** Backed by `RealTimeClockRuntimeDxe` (PL031 RTC on `aarch64`, CMOS RTC on `x86_64`) and `FaultTolerantWriteDxe` + `VariableRuntimeDxe`.
* **QEMU Hardware:** Requires writable `pflash` vars (`-drive if=pflash,format=raw,file=./vars.fd`). Supports `-rtc base=YYYY-MM-DDTHH:MM:SS` for time-travel testing on both architectures.
* **Rust Crate Coverage:** Full high-level wrappers in `uefi`.

### `1-4-melt-efi`
* **UEFI Spec:** §12.9 (`GOP::Blt` with `EfiBltVideoToBuffer`), §7.4 (`LoadImage`, `StartImage`, `UnloadImage`).
* **EDK2 Availability:** **OOTB (Both).** QEMU's `virtio-gpu-pci` GOP driver (`VirtioGpuDxe`) maintains a shadow framebuffer in RAM, so `EfiBltVideoToBuffer` is fast and works reliably on both architectures.
* **QEMU Hardware:** Standard `-device virtio-gpu-pci`.
* **Rust Crate Coverage:** Full high-level wrappers in `uefi` (`boot::load_image`, `boot::start_image`, `BltOp::VideoToBuffer`).

### `2-3-bios-zork-efi`
* **UEFI Spec:** §33–34 (`EFI_HII_DATABASE_PROTOCOL`, `EFI_HII_CONFIG_ACCESS_PROTOCOL`, `EFI_FORM_BROWSER2_PROTOCOL`, IFR binary opcodes), §12.4 (`EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL`), §12.9 (`GOP`), §8.5.1 (`ResetSystem(EfiResetWarm)`).
* **EDK2 Availability:** **OOTB (Both).** `HiiDatabaseDxe`, `SetupBrowserDxe`, and `DisplayEngineDxe` are compiled into both `ArmVirtQemu` and `OvmfPkg`.
* **QEMU Hardware:** Works on both `-M virt` and `-M q35` (and headless `-nographic` for Stage 2 fallback). Note: `ArmVirtQemu` defaults `SimpleTextOutput` to `100x31` rather than `80x25` unless mode `0` is queried/selected.
* **Rust Crate Coverage:** `uefi_raw::protocol::hii` provides raw `HiiDatabaseProtocol`, `HiiConfigAccessProtocol`, and `FormBrowser2Protocol` structs/GUIDs; binary IFR opcode construction (`ifr_builder.rs`) is custom `#[repr(C, packed)]`.

### `3-4-tty-wolf-efi`
* **UEFI Spec:** §12.4 (`EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL` — `OutputString`, `SetAttribute`, `SetCursorPosition`, `QueryMode`).
* **EDK2 Availability:** **OOTB (Both).** `ConSplitterDxe` + `GraphicsConsoleDxe` + `TerminalDxe` are always active.
* **QEMU Hardware:** Works identically over graphical GOP (`GraphicsConsoleDxe`) and `-nographic` serial (`TerminalDxe` over PL011 UART on `aarch64` or 16550 UART on `x86_64`). Note: `TerminalDxe` maps UEFI 16-color attributes to ANSI escapes, where bright background bits (`0x80`) are stripped per UEFI §12.4.1—confirming your `'▀'`/`'▄'` swapper is mandatory.
* **Rust Crate Coverage:** Full high-level wrapper in `uefi::proto::console::text::Output`.

### `9-6-efi-boot-roulette`
* **UEFI Spec:** §3.1.3 (`EFI_LOAD_OPTION`), §3.3 (`BootOrder`, `Boot0000..BootFFFF`, `BootNext`, `OsIndications`), §10.3 (`EFI_DEVICE_PATH_PROTOCOL` `MediaFilePath` node), §8.5.1 (`ResetSystem(EfiResetWarm)`).
* **EDK2 Availability:** **OOTB (Both).** `BdsDxe` natively parses `BootNext` and `BootXXXX` `EFI_LOAD_OPTION` variables across warm resets on both `ArmVirtQemu` and `OvmfPkg`.
* **QEMU Hardware:** Standard `fat:rw:esp` + writable `pflash` vars.
* **Rust Crate Coverage:** `uefi::proto::device_path::build` helps assemble `DevicePath` nodes; `EFI_LOAD_OPTION` header serialization (`Attributes: u32`, `FilePathListLength: u16`, UCS-2 description, `FilePathList`) is custom byte packing.

### `4-4-capsule-loop-efi`
* **UEFI Spec:** §8.5.3 (`UpdateCapsule`, `QueryCapsuleCapabilities`, `EFI_CAPSULE_HEADER`, `EFI_CAPSULE_BLOCK_DESCRIPTOR`, `CAPSULE_FLAGS_PERSIST_ACROSS_RESET`), §4.6 (`EFI_CONFIGURATION_TABLE` capsule recovery).
* **EDK2 Availability:** **Split (`OvmfPkg` vs. `ArmVirtQemu`).** Both include `CapsuleRuntimeDxe`, **however** true `PERSIST_ACROSS_RESET` coalescing across warm reboots requires PEI-phase capsule coalescing (`CapsulePei`), which is wired into `OvmfPkg` (`q35`) but **historically stubbed or reset-wiped on `ArmVirtQemu`** because PSCI `SYSTEM_RESET` reinitializes guest RAM state in QEMU.
* **QEMU Hardware:** Reliable on `-M q35` (`x86_64`); on `-M virt` (`aarch64`), test `QueryCapsuleCapabilities` at boot and expect `UNSUPPORTED` or non-persistent DRAM across PSCI warm reset unless custom QEMU flags are used.
* **Rust Crate Coverage:** `uefi_raw::capsule` defines `CapsuleHeader` and `CapsuleBlockDescriptor`; `uefi::runtime::update_capsule` wraps the runtime call.

---

## Domain 2: Firmware Tables, Memory Maps, Bus Introspection & Telemetry

### `2-4-silicon-totem-efi`
* **UEFI Spec:** §12.9.2 (`EFI_EDID_ACTIVE_PROTOCOL`, `EFI_EDID_DISCOVERED_PROTOCOL`), §4.6 (`SMBIOS_TABLE_GUID` / `SMBIOS3_TABLE_GUID` in `EFI_CONFIGURATION_TABLE`).
* **EDK2 Availability:** **OOTB (Both).** `VirtioGpuDxe` installs `EFI_EDID_ACTIVE_PROTOCOL` when QEMU exposes EDID (`edid=on`, default in modern QEMU), and `SmbiosDxe` populates SMBIOS 3.0 tables from QEMU `fw_cfg` on both architectures.
* **QEMU Hardware:** `-device virtio-gpu-pci,edid=on,xres=1280,yres=800` (custom resolutions/EDID parameters work on both `aarch64` and `x86_64`).
* **Rust Crate Coverage:** `uefi::table::cfg::SMBIOS3_GUID` and `uefi_raw::protocol::console::EdidActiveProtocol` are available; EDID 1.3/1.4 128-byte block & SMBIOS structure parsing are custom `#[repr(C, packed)]`.

### `8-4-efivar-git-log`
* **UEFI Spec:** §8.2 (`GetNextVariableName`, `GetVariable`, `QueryVariableInfo`), §7.2 (`GetMemoryMap`, `EFI_MEMORY_DESCRIPTOR`), §3.1.3 (`EFI_LOAD_OPTION`).
* **EDK2 Availability:** **OOTB (Both).**
* **QEMU Hardware:** Standard QEMU setup.
* **Rust Crate Coverage:** Full high-level wrappers in `uefi::runtime::variable_keys()` and `uefi::boot::memory_map()`.

### `7-6-root-bridge-scope`
* **UEFI Spec:** §14.2 (`EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL` — `Mem.Read`, `Mem.Write`, `Io.Read`, `Io.Write`, `Configuration`).
* **EDK2 Availability:** **OOTB (Both).** Installed by `PciHostBridgeDxe` on both `ArmVirtQemu` and `OvmfPkg`.
* **QEMU Hardware:** Works on both `-M virt` and `-M q35` for PCIe MMIO BARs (such as `qemu-xhci` `MFINDEX` at `OperationalBase + 0x00`). **Caveat:** `RootBridgeIo.Io.Read` (legacy port I/O `0x0000..=0xFFFF`) is only valid on `x86_64` (`q35`); on `aarch64` (`-M virt`), all hardware access is MMIO.
* **Rust Crate Coverage:** `uefi_raw::protocol::pci::PciRootBridgeIoProtocol` exists in `uefi-raw`; safe ergonomic wrappers are custom.

### `5-4-efi-bus-poker`
* **UEFI Spec:** §14.5 (`EFI_SMBUS_HC_PROTOCOL`), §7.5 (`SetWatchdogTimer`), §14.2 (`EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL`).
* **EDK2 Availability:** **Split (`x86_64` OOTB / `aarch64` Absent).** `OvmfPkg` includes `SmbusHcDxe` (`OvmfPkg/SmbusConfigDxe` + `PcAtChipsetPkg` / ICH9 SMBus driver). **`ArmVirtQemu` has no SMBus controller and omits `EFI_SMBUS_HC_PROTOCOL` entirely.**
* **QEMU Hardware:** On `-M q35`, QEMU emulates ICH9 SMBus (`8086:2930`) with virtual SPD EEPROMs at `0x50..=0x57`. On `-M virt` (`aarch64`), use the documented fallback scanning PCI ECAM config space via `PciRootBridgeIo` + PL031 RTC / GIC registers; `SetWatchdogTimer` works OOTB on both architectures.
* **Rust Crate Coverage:** `uefi::boot::set_watchdog_timer` is wrapped in `uefi`; `EFI_SMBUS_HC_PROTOCOL` requires a small custom `#[repr(C)]` FFI struct + GUID (`e49d33ed-513d-4634-b698-6f5ef575c200`).

### `3-1-sector-crawler-efi`
* **UEFI Spec:** §13.9 (`EFI_BLOCK_IO_PROTOCOL`), §10.2–10.3 (`EFI_DEVICE_PATH_PROTOCOL` binary TLV nodes).
* **EDK2 Availability:** **OOTB (Both).** `DiskIoDxe`, `PartitionDxe`, and `VirtioBlkDxe` are standard.
* **QEMU Hardware:** Standard `-device virtio-blk-pci` (attach a secondary raw disk image for exploration).
* **Rust Crate Coverage:** Full high-level wrappers in `uefi::proto::media::block::BlockIO` and `uefi::proto::device_path`.

### `9-2-efi-disk-carver`
* **UEFI Spec:** §13.7 (`EFI_DISK_IO_PROTOCOL` — unaligned `ReadDisk`), §13.8 (`EFI_DISK_IO2_PROTOCOL` — non-blocking `ReadDiskEx` with `EFI_DISK_IO2_TOKEN`).
* **EDK2 Availability:** **OOTB (Both).** `MdeModulePkg/Universal/Disk/DiskIoDxe/DiskIoDxe.inf` installs both `DiskIo` and `DiskIo2` on every `BlockIo` handle in `ArmVirtQemu` and `OvmfPkg`.
* **QEMU Hardware:** Standard `-device virtio-blk-pci` with a crafted raw `evidence.img`.
* **Rust Crate Coverage:** `uefi::proto::media::disk::DiskIo` and `DiskIo2` are wrapped in `uefi`.

### `3-2-silicon-terrarium-efi`
* **UEFI Spec:** §4.6 (`ACPI_20_TABLE_GUID` -> `RSDP` / `XSDT` / `FACP` / `MADT`), §14.4 (`EFI_PCI_IO_PROTOCOL`).
* **EDK2 Availability:** **OOTB (Both).** `AcpiTableDxe` and `PciBusDxe` are standard. Note: on `aarch64`, `MADT` contains `GICC` / `GICD` sub-tables (type `0x0B`/`0x0C`) instead of `x86_64` `Local APIC` / `I/O APIC` entries (type `0x00`/`0x01`).
* **QEMU Hardware:** Works on both `-M virt` and `-M q35`; add multiple VirtIO PCI devices (`virtio-gpu-pci`, `virtio-net-pci`, `virtio-rng-pci`, `qemu-xhci`) to enrich the ecosystem.
* **Rust Crate Coverage:** `uefi::proto::pci::PciIo` and `uefi::table::cfg::ACPI2_GUID` are available; ACPI SDT/MADT sub-table parsing is custom `#[repr(C, packed)]`.

### `9-4-efi-fpdt-archaeologist`
* **UEFI Spec:** ACPI 6.5 §5.2.24 (`FPDT` — Firmware Performance Data Table, `FBPT` Basic Boot Performance Table), §37.2 (`EFI_TIMESTAMP_PROTOCOL`), PI Spec Vol. 2 (`PerformanceProtocol` / `FPDT` records).
* **EDK2 Availability:** **OOTB (Both — with richer records in `edk2-stable202608`).** `MdeModulePkg/Universal/Acpi/FirmwarePerformanceDataTableDxe/FirmwarePerformanceDxe.inf` and `TimestampDxe` are included in `ArmVirtQemu` and `OvmfPkg`. In `edk2-stable202608`, `ArmVirtPkg` + `ArmTransferListLib` populate granular SEC/PEI/DXE boot-phase records on `aarch64`.
* **QEMU Hardware:** Standard `-M virt` or `-M q35`.
* **Rust Crate Coverage:** `EFI_TIMESTAMP_PROTOCOL` (`afbfde41-2e6e-4262-ba65-62b9236e5495`) and `FPDT` / `FBPT` headers require custom `#[repr(C, packed)]` definitions.

### `0-3-debug-efi`
* **UEFI Spec:** §18.2 (`EFI_DEBUG_SUPPORT_PROTOCOL` — `RegisterExceptionCallback`), PI Spec Vol. 2 (`EFI_CPU_ARCH_PROTOCOL`), §7.2 (`GetMemoryMap`), §14.2 (`EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL`), §12.8 (`EFI_SERIAL_IO_PROTOCOL`), §12.9 (`GOP`).
* **EDK2 Availability:** **Mixed (`CpuArchProtocol` OOTB / `DebugSupport` Architecture-Dependent).**
  * `EFI_CPU_ARCH_PROTOCOL` (`RegisterInterruptHandler`) is **OOTB on both** (`ArmPkg/Drivers/CpuDxe/CpuDxe.inf` on `aarch64`, `UefiCpuPkg/CpuDxe/CpuDxe.inf` on `x86_64`).
  * `EFI_DEBUG_SUPPORT_PROTOCOL` (`MdeModulePkg/Universal/DebugSupportDxe/DebugSupportDxe.inf`) is compiled into `OvmfPkg` (`x86_64`), **but omitted from default `ArmVirtQemu.dsc`**. On `aarch64`, hook synchronous exceptions directly via `EFI_CPU_ARCH_PROTOCOL::RegisterInterruptHandler` (GUID `26baccb1-6f42-11d4-bce7-0080c73c8881`) or add `DebugSupportDxe.inf` to a custom `ArmVirtQemu` build.
  * `EFI_MEMORY_ATTRIBUTE_PROTOCOL` is **OOTB in `edk2-stable202608`** on both architectures—call `clear_memory_attributes(addr, 4096, EFI_MEMORY_XP | EFI_MEMORY_RO)` so the `A`/`T`/`G` scratch page is both writable and executable.
* **QEMU Hardware:** Standard `-M virt -accel hvf` or `-M q35`.
* **Rust Crate Coverage:** `uefi_raw::protocol::memory_protection::MemoryAttributeProtocol` and `uefi_raw::protocol::misc::Timestamp` exist; `EFI_CPU_ARCH_PROTOCOL` and `EFI_DEBUG_SUPPORT_PROTOCOL` (`EFI_SYSTEM_CONTEXT_AARCH64` / `X64`) require custom `#[repr(C)]` FFI structs.

### `7-4-acpi-xray-efi`
* **UEFI Spec:** §20.2 (`EFI_ACPI_SDT_PROTOCOL` — `GetAcpiTable`, `Open`, `OpenSdt`, `Close`, `GetChild`, `GetOption`).
* **EDK2 Availability:** **OOTB (Both).** Provided by `MdeModulePkg/Universal/Acpi/AcpiTableDxe/AcpiTableDxe.inf` (`PcdInstallAcpiSdtProtocol = TRUE` in both `ArmVirtQemu.dsc` and `OvmfPkg`).
* **QEMU Hardware:** Standard `-M virt` (exposes QEMU's generated `DSDT`, `FACP`, `APIC`, `MCFG`, `GTDT`, `SPCR`) and `-M q35`.
* **Rust Crate Coverage:** `uefi_raw::protocol::acpi::AcpiTableProtocol` is in `uefi-raw`; `EFI_ACPI_SDT_PROTOCOL` (`eb97088e-cfdf-49c6-be4b-d906a5b20e86`) requires a custom `#[repr(C)]` FFI struct.

---

## Domain 3: Storage, Pass-Through Controllers, Self-Inspection & Protocol Providers

### `8-7-efi-pe-quine-theater`
* **UEFI Spec:** §9.1 (`EFI_LOADED_IMAGE_PROTOCOL` — `ImageBase`, `ImageSize`), §12.9 (`GOP`).
* **EDK2 Availability:** **OOTB (Both).** Note: `edk2-stable202608` maps `.text` as `RO + X`, `.rodata` as `RO + XP`, and `.data` as `RW + XP`—strictly read `VirtualAddress..VirtualAddress + VirtualSize` bounds per PE section header rather than scanning unmapped inter-section gaps.
* **QEMU Hardware:** Standard `-M virt` or `-M q35`.
* **Rust Crate Coverage:** `uefi::proto::loaded_image::LoadedImage` (`info()`) is wrapped in `uefi`; PE32+ header parsing is custom `#[repr(C, packed)]`.

### `4-1-efi-mitosis`
* **UEFI Spec:** §9.1 (`EFI_LOADED_IMAGE_PROTOCOL`), §13.4–13.5 (`EFI_SIMPLE_FILE_SYSTEM_PROTOCOL`, `EFI_FILE_PROTOCOL`), §7.4 (`LoadImage`, `StartImage`), §3.3 (`BootNext` + `ResetSystem(EfiResetWarm)`).
* **EDK2 Availability:** **OOTB (Both).** `FatDxe` + `DiskIoDxe` + `PartitionDxe` are standard.
* **QEMU Hardware:** **Important QEMU quirk:** QEMU's virtual `fat:rw:esp` directory driver is notorious for corrupting or failing directory writes when guest `FatDxe` creates new files (`GEN_0042.EFI`). Attach a real raw FAT32 disk image (`-drive if=none,id=hd0,format=raw,file=target/dist/esp.img -device virtio-blk-pci,drive=hd0`) instead of `fat:rw:` for reliable file creation/mutation!
* **Rust Crate Coverage:** Full high-level wrappers in `uefi::fs::FileSystem` and `uefi::boot`.

### `8-3-efi-ramdisk-tarot`
* **UEFI Spec:** §13.14 (`EFI_RAM_DISK_PROTOCOL` — `Register`, `Unregister`), §37.5 (`EFI_RNG_PROTOCOL`).
* **EDK2 Availability:** **OOTB (Both).** `MdeModulePkg/Universal/Disk/RamDiskDxe/RamDiskDxe.inf` is included in both `ArmVirtQemu.dsc` and `OvmfPkg`. Once `RamDisk::register` runs on a formatted FAT12/FAT16 buffer, EDK2's `PartitionDxe` + `FatDxe` automatically mount it as `fsX:`!
* **QEMU Hardware:** Add `-object rng-random,id=rng0,filename=/dev/urandom -device virtio-rng-pci,rng=rng0` for `EFI_RNG_PROTOCOL`.
* **Rust Crate Coverage:** `uefi_raw::protocol::disk::RamDiskProtocol` and `uefi::proto::rng::Rng` exist; FAT12/FAT16 superfloppy image formatting is custom byte synthesis.

### `7-3-nvme-polygraph-efi`
* **UEFI Spec:** §13.13 (`EFI_NVM_EXPRESS_PASS_THRU_PROTOCOL` — `PassThru`, `GetNextNamespace`, `BuildDevicePath`).
* **EDK2 Availability:** **OOTB (Both).** `MdeModulePkg/Bus/Pci/NvmExpressDxe/NvmExpressDxe.inf` is compiled into both `ArmVirtQemu` and `OvmfPkg`.
* **QEMU Hardware:** Add `-drive if=none,id=nvme0,format=raw,file=target/dist/nvme-scratch.img -device nvme,serial=DEADCAFEEFI01,drive=nvme0` (supported on both `-M virt` and `-M q35`).
* **Rust Crate Coverage:** `uefi_raw::protocol::nvme::NvmExpressPassThruProtocol` exists in `uefi-raw`; 64-byte SQE and 512-byte SMART `LID 0x02` structs are custom `#[repr(C)]`.

### `6-4-efi-tape-deck`
* **UEFI Spec:** §14.7 (`EFI_EXT_SCSI_PASS_THRU_PROTOCOL` — `PassThru`, `GetNextTargetLun`).
* **EDK2 Availability:** **OOTB (Both).** `OvmfPkg/VirtioScsiDxe/VirtioScsi.inf` + `MdeModulePkg/Bus/Scsi/ScsiBusDxe` + `ScsiDiskDxe` are included in both `ArmVirtQemu` and `OvmfPkg`.
* **QEMU Hardware:** `-device virtio-scsi-pci,id=scsi0 -drive if=none,id=tape0,format=raw,file=target/dist/tape.img -device scsi-hd,bus=scsi0.0,lun=1,drive=tape0` (works on both `aarch64` and `x86_64`).
* **Rust Crate Coverage:** `uefi_raw::protocol::scsi::ExtScsiPassThruProtocol` exists in `uefi-raw`; SCSI CDBs (`INQUIRY`, `READ(10)`, `WRITE(10)`) are custom `#[repr(C, packed)]`.

### `5-2-ghost-drive-efi`
* **UEFI Spec:** §7.3 (`InstallMultipleProtocolInterfaces`, `UninstallMultipleProtocolInterfaces`, `ConnectController`), §13.9 (`EFI_BLOCK_IO_PROTOCOL`), §10.2 (`EFI_DEVICE_PATH_PROTOCOL`).
* **EDK2 Availability:** **OOTB (Both).** Installing `BlockIo` + `DevicePath` onto a new handle and calling `ConnectController` causes EDK2's `PartitionDxe` and `FatDxe` to bind automatically and expose `fsX:` to child images / `Shell.efi`.
* **QEMU Hardware:** Standard `-M virt` or `-M q35` (bundle `Shell.efi` on the ESP to test `map -r`).
* **Rust Crate Coverage:** `uefi::boot::install_protocol_interface` and `uefi_raw::protocol::block::BlockIoProtocol` exist; `extern "efiapi"` `ReadBlocks`/`WriteBlocks` trampolines are custom.

### `6-6-shell-rpg-efi`
* **UEFI Spec:** UEFI Shell Spec 2.2 §2.3 (`EFI_SHELL_DYNAMIC_COMMAND_PROTOCOL` — `CommandHandler`, `GetHelp`), §2.1 (`EFI_SHELL_PROTOCOL` — `SetEnv`, `GetEnv`), §2.2 (`EFI_SHELL_PARAMETERS_PROTOCOL`).
* **EDK2 Availability:** **OOTB (Both — when running `Shell.efi`).** Both `ArmVirtQemu` and `OvmfPkg` bundle `ShellPkg/Application/Shell/Shell.inf` (usually built with dynamic commands enabled). Note: to stay resident after returning to the shell prompt, either compile as `subsystem = "efi-boot-service-driver"` and load via `load shell-rpg-efi.efi` in `startup.nsh`, or launch `Shell.efi` as a child image via `LoadImage`/`StartImage`.
* **QEMU Hardware:** Standard `-M virt` or `-M q35`.
* **Rust Crate Coverage:** `uefi_raw::protocol::shell` and `shell_params` exist in `uefi-raw`; `EFI_SHELL_DYNAMIC_COMMAND_PROTOCOL` (`3c7200e9-005f-4ea4-87de-a3dfac8a27c3`) requires a custom `#[repr(C)]` FFI struct.

### `9-5-efi-driver-hijack`
* **UEFI Spec:** §11.1 (`EFI_DRIVER_BINDING_PROTOCOL` — `Supported`, `Start`, `Stop`), §7.3 (`LocateHandleBuffer`, `ProtocolsPerHandle`, `OpenProtocolInformation`, `DisconnectController`, `ConnectController`).
* **EDK2 Availability:** **OOTB (Both).** The EFI Driver Model is the core of `DxeCore` on both architectures.
* **QEMU Hardware:** Standard `-M virt` or `-M q35`.
* **Rust Crate Coverage:** `uefi::boot` wraps handle/protocol enumeration and connect/disconnect; `uefi_raw::protocol::driver::DriverBindingProtocol` provides the raw vtable struct.

---

## Domain 4: Networking, Serial IP & Distributed Multi-VM Protocols

### `5-1-efi-ether-forge`
* **UEFI Spec:** §24.1 (`EFI_MANAGED_NETWORK_PROTOCOL` & `EFI_MANAGED_NETWORK_SERVICE_BINDING_PROTOCOL`), §24.2 (`EFI_SIMPLE_NETWORK_PROTOCOL`).
* **EDK2 Availability:** **OOTB (Both).** `OvmfPkg/VirtioNetDxe/VirtioNet.inf` + `NetworkPkg/SnpDxe` + `NetworkPkg/MnpDxe` are compiled into both `ArmVirtQemu` and `OvmfPkg` by default.
* **QEMU Hardware:** `-device virtio-net-pci,netdev=n0 -netdev socket,id=n0,...` (works identically on `aarch64` and `x86_64`).
* **Rust Crate Coverage:** `uefi_raw::protocol::network` includes `ManagedNetworkProtocol` and `SimpleNetworkProtocol`; safe async token wrappers are custom.

### `9-3-efi-pxe-cast`
* **UEFI Spec:** §24.3 (`EFI_PXE_BASE_CODE_PROTOCOL` — `Start`, `Dhcp`, `Mtftp`, `UdpWrite`, `UdpRead`, `Arp`).
* **EDK2 Availability:** **OOTB (Both).** `NetworkPkg/UefiPxeBcDxe/UefiPxeBcDxe.inf` is included in both `ArmVirtQemu` and `OvmfPkg`.
* **QEMU Hardware:** `-device virtio-net-pci,netdev=u0 -netdev user,id=u0,tftp=target/dist/tftp` (QEMU's built-in SLIRP TFTP daemon works OOTB on macOS).
* **Rust Crate Coverage:** `uefi::proto::network::pxe::BaseCode` is wrapped in `uefi`!

### `8-5-efi-serial-ppp-doom`
* **UEFI Spec:** §12.8 (`EFI_SERIAL_IO_PROTOCOL` — `Read`, `Write`, `SetAttributes`).
* **EDK2 Availability:** **OOTB (Both).** Backed by `SerialDxe` over PL011 UART on `ArmVirtQemu` and 16550 UART on `OvmfPkg`. **Tip:** Pass `-serial stdio -serial unix:/tmp/uefi-slip.sock,server,nowait` so `SerialIo` handle #0 stays available for console/logs while handle #1 carries raw binary SLIP frames without collision.
* **QEMU Hardware:** `-M virt` supports multiple `-serial` PL011 ports; `-M q35` supports multiple 16550 COM ports.
* **Rust Crate Coverage:** `uefi::proto::console::serial::Serial` is wrapped in `uefi`.

### `6-2-efi-numbers-station`
* **UEFI Spec:** §26.1 (`EFI_UDP4_PROTOCOL` & `EFI_UDP4_SERVICE_BINDING_PROTOCOL` — `Groups` multicast), §26.2 (`EFI_DNS4_PROTOCOL` & `EFI_DNS4_SERVICE_BINDING_PROTOCOL`).
* **EDK2 Availability:** **OOTB (Both).** `NetworkPkg/Udp4Dxe` and `NetworkPkg/DnsDxe` are standard in both `ArmVirtQemu` and `OvmfPkg`.
* **QEMU Hardware:** `-device virtio-net-pci,netdev=lan0 -netdev socket,id=lan0,mcast=230.0.0.1:1234` (multicast socket works natively on macOS).
* **Rust Crate Coverage:** `uefi_raw::protocol::network` provides `Udp4Protocol` and `Dns4Protocol` bindings.

### `2-1-efi-net-arcade`
* **UEFI Spec:** §25.1 (`EFI_TCP4_PROTOCOL` & `EFI_TCP4_SERVICE_BINDING_PROTOCOL`), §25.2 (`EFI_DHCP4_PROTOCOL`), §29.1 (`EFI_HTTP_PROTOCOL`).
* **EDK2 Availability:** **OOTB (Both).** `TcpDxe`, `Dhcp4Dxe`, `Ip4Dxe`, and `HttpDxe` are compiled into both `ArmVirtQemu` and `OvmfPkg`.
* **QEMU Hardware:** `-device virtio-net-pci,netdev=n0 -netdev socket,id=n0,listen=:1234` / `connect=127.0.0.1:1234` (or `-netdev user` for HTTP mode).
* **Rust Crate Coverage:** `uefi_raw::protocol::network` provides `Tcp4Protocol`, `Dhcp4Protocol`, and `HttpProtocol` raw bindings.

### `7-1-efi-redfish-pong`
* **UEFI Spec:** §29.1 (`EFI_HTTP_PROTOCOL`), §29.4 (`EFI_REST_JSON_STRUCTURE_PROTOCOL` — `Register`, `ToStructure`, `ToJson`, `Destructor`).
* **EDK2 Availability:** **Split (`HttpDxe` OOTB / `RestJsonStructureDxe` Omitted in Stock QEMU Builds).**
  * `HttpDxe` is OOTB on both.
  * `RedfishPkg/RestJsonStructureDxe/RestJsonStructureDxe.inf` exists in upstream EDK2, **but `REDFISH_ENABLE` defaults to `FALSE` in both `ArmVirtQemu.dsc` and `OvmfPkg*.dsc`**. To use firmware-native JSON hydration, either build EDK2 with `-D REDFISH_ENABLE=TRUE` (or add `RestJsonStructureDxe.inf` to `.dsc`/`.fdf`) or keep a tiny `#![no_std]` JSON parser fallback in `lib.rs` when `LocateProtocol(&RestJsonStructureProtocol::GUID)` returns `NOT_FOUND`.
* **QEMU Hardware:** Standard `-device virtio-net-pci,netdev=u0 -netdev user,id=u0` (macOS host reachable at `10.0.2.2`).
* **Rust Crate Coverage:** `EFI_REST_JSON_STRUCTURE_PROTOCOL` (`a9a048f6-48a0-4714-b7da-a9ad87d4dad8`) requires a custom `#[repr(C)]` FFI struct.

### `8-1-efi-vnc-parasite`
* **UEFI Spec:** §12.9 (`GOP::Blt` function-pointer hook), §25.1 (`EFI_TCP4_PROTOCOL`), §12.5 (`EFI_SIMPLE_POINTER_PROTOCOL`), §12.3 (`EFI_SIMPLE_TEXT_INPUT_EX_PROTOCOL`).
* **EDK2 Availability:** **OOTB (Both).** Note: because `edk2-stable202608` maps `EfiBootServicesData` as `NX` (`EFI_MEMORY_XP`), ensure the `extern "efiapi"` `Blt` trampoline function lives inside the driver's own `.text` segment (which is `RO + X`), while mutable dirty-tile state lives in `.data` / `EfiBootServicesData`—never generate executable shellcode in data pages.
* **QEMU Hardware:** `-device virtio-net-pci,netdev=u0 -netdev user,id=u0,hostfwd=tcp::5901-:5900` (connect via macOS Screen Sharing `vnc://127.0.0.1:5901`).
* **Rust Crate Coverage:** `uefi_raw::protocol::console::GraphicsOutputProtocol` and `Tcp4Protocol` are in `uefi-raw`.

### `6-5-efi-tls-orrery`
* **UEFI Spec:** §29.2 (`EFI_TLS_PROTOCOL`, `EFI_TLS_SERVICE_BINDING_PROTOCOL`, `EFI_TLS_CONFIGURATION_PROTOCOL`), §25.1 (`EFI_TCP4_PROTOCOL`).
* **EDK2 Availability:** **Usually OOTB in QEMU prebuilts (Verify `NETWORK_TLS_ENABLE`).** Upstream QEMU builds `ArmVirtQemu` and `OvmfPkg` with `-D NETWORK_TLS_ENABLE=TRUE` (`NetworkPkg/TlsDxe/TlsDxe.inf`), which in `edk2-stable202608` is backed by **OpenSSL 3.5.1** for full TLS 1.3 support. (Some minimal distro OVMF builds disable TLS; check `TlsServiceBinding` at boot).
* **QEMU Hardware:** `-device virtio-net-pci,netdev=u0 -netdev user,id=u0`.
* **Rust Crate Coverage:** `uefi_raw::protocol::network::TlsProtocol` and `TlsConfigurationProtocol` exist in `uefi-raw`.

---

## Domain 5: Cryptography, Security & Firmware HII / Localization

### `1-5-nvram-vault-efi`
* **UEFI Spec:** §8.2 (`GetVariable`, `SetVariable`, `QueryVariableInfo`), §12.9 (`GOP`), §12.3 (`SimpleTextInput`).
* **EDK2 Availability:** **OOTB (Both).**
* **QEMU Hardware:** Standard writable `pflash` vars (`-drive if=pflash,format=raw,file=./vars.fd`).
* **Rust Crate Coverage:** Full high-level wrappers in `uefi::runtime`; encryption uses `chacha20poly1305` + `zeroize` (`no_std`).

### `8-6-efi-unicode-collator`
* **UEFI Spec:** §19.1 (`EFI_UNICODE_COLLATION_PROTOCOL` / `EFI_UNICODE_COLLATION_PROTOCOL2` — `StriColl`, `MetaiMatch`, `StrLwr`, `StrUpr`, `FatToStr`, `StrToFat`).
* **EDK2 Availability:** **OOTB (Both).** `MdeModulePkg/Universal/Disk/UnicodeCollation/EnglishDxe/EnglishDxe.inf` is compiled into both `ArmVirtQemu` and `OvmfPkg` (required by `FatDxe`). Note: stock QEMU firmware includes only `EnglishDxe` (`"en"`), so `SupportedLanguages` will report `"en"` unless additional locale drivers are linked.
* **QEMU Hardware:** Standard `-M virt` or `-M q35`.
* **Rust Crate Coverage:** `uefi_raw::protocol::string::UnicodeCollation2Protocol` is in `uefi-raw`!

### `4-3-efi-lava-lamp`
* **UEFI Spec:** §37.5 (`EFI_RNG_PROTOCOL`), §28.2 (`EFI_HASH2_PROTOCOL` & `EFI_HASH2_SERVICE_BINDING_PROTOCOL`).
* **EDK2 Availability:** **Mixed (`RngDxe` OOTB / `Hash2Dxe` Conditional).**
  * `OvmfPkg/VirtioRngDxe/VirtioRng.inf` is **OOTB on both** `ArmVirtQemu` and `OvmfPkg`.
  * `SecurityPkg/Hash2DxeCrypto/Hash2DxeCrypto.inf` exists in upstream EDK2, **but is omitted from default `ArmVirtQemu.dsc`** unless explicitly included (it is included in some `OvmfPkg` Secure Boot builds). Keep your documented `#![no_std]` SHA-256 fallback in `lib.rs` when `Hash2ServiceBinding` returns `NOT_FOUND`!
* **QEMU Hardware:** `-object rng-random,id=rng0,filename=/dev/urandom -device virtio-rng-pci,rng=rng0`.
* **Rust Crate Coverage:** `uefi::proto::rng::Rng` is wrapped in `uefi`; `EFI_HASH2_PROTOCOL` (`da836f8d-217f-4ca0-99c2-1c4a1972d4b0`) requires a custom `#[repr(C)]` FFI struct if used.

### `7-5-seal-of-quality-efi`
* **UEFI Spec:** §32.6 (`EFI_PKCS7_VERIFY_PROTOCOL` — `VerifyBuffer`, `VerifySignature`).
* **EDK2 Availability:** **Conditional (`SECURE_BOOT_ENABLE`).** `SecurityPkg/Pkcs7VerifyDxe/Pkcs7VerifyDxe.inf` is compiled in when `SECURE_BOOT_ENABLE=TRUE`. QEMU's prebuilt `edk2-aarch64-code.fd` and `edk2-x86_64-code.fd` are typically built with `SECURE_BOOT_ENABLE=TRUE`, so `Pkcs7VerifyDxe` is available OOTB—keep the SHA-256 fallback in `lib.rs` in case a custom `.fd` disables Secure Boot.
* **QEMU Hardware:** Standard `-M virt` or `-M q35`.
* **Rust Crate Coverage:** `EFI_PKCS7_VERIFY_PROTOCOL` (`47889fb2-d671-4fab-a0ca-df0e53dfe736`) requires a custom `#[repr(C)]` FFI struct (`verify_buffer` takes a `NULL`-terminated array of `*const EfiCertX509`).

### `5-3-glyph-virus-efi`
* **UEFI Spec:** §34.8 (`EFI_HII_DATABASE_PROTOCOL` — `NewPackageList`), §34.7 (`EFI_HII_FONT_PROTOCOL` — `StringToImage`, `GetGlyph`), §33.3.6 (`EFI_HII_SIMPLE_FONT_PACKAGE`).
* **EDK2 Availability:** **OOTB (Both).** `HiiDatabaseDxe` implements both `EFI_HII_DATABASE_PROTOCOL` and `EFI_HII_FONT_PROTOCOL` in `ArmVirtQemu` and `OvmfPkg`.
* **QEMU Hardware:** Standard graphical GOP (`-device virtio-gpu-pci`, since `GraphicsConsoleDxe` queries `HiiFont` when rendering text on GOP).
* **Rust Crate Coverage:** `uefi_raw::protocol::hii` defines `HiiDatabaseProtocol` and `HiiFontProtocol`; `EFI_HII_SIMPLE_FONT_PACKAGE_HDR` + `EFI_NARROW_GLYPH` (`22` bytes) are custom `#[repr(C, packed)]`.

### `7-2-efi-launch-key`
* **UEFI Spec:** §36.1 (`EFI_SMART_CARD_READER_PROTOCOL` — `SCardConnect`, `SCardDisconnect`, `SCardStatus`, `SCardTransmit`).
* **EDK2 Availability:** **Upstream `.inf` Only (Omitted in Stock QEMU Builds).** EDK2 includes `MdeModulePkg/Bus/Usb/UsbSmartCardReaderDxe/UsbSmartCardReaderDxe.inf` (which binds to USB CCID class `0x0B` devices over `EFI_USB_IO_PROTOCOL`), **but it is not listed in default `ArmVirtQemu.dsc` or `OvmfPkg*.dsc`**.
  * **Two clean paths:** (1) Add `MdeModulePkg/Bus/Usb/UsbSmartCardReaderDxe/UsbSmartCardReaderDxe.inf` to a custom `.fd` build, **or** (2) talk directly to the USB CCID bulk endpoints (`PC_to_RDR_IccPowerOn`, `PC_to_RDR_XfrBlock`) via `uefi::proto::usb::UsbIo` (which *is* OOTB!) and expose your own `SmartCardReader` trait in `efi-shell` alongside the software ISO-7816 card simulator.
* **QEMU Hardware:** `-device qemu-xhci -device usb-ccid -device ccid-card-emulated,...` (emulated on both `aarch64` and `x86_64` QEMU `11.2.0`).
* **Rust Crate Coverage:** `uefi::proto::usb::UsbIo` is wrapped in `uefi`; `EFI_SMART_CARD_READER_PROTOCOL` (`2a4d1adf-21dc-4b81-a42f-8b8e2388e3ac`) is a custom `#[repr(C)]` FFI struct.

### `4-2-tpm-hellraiser-efi`
* **UEFI Spec:** TCG EFI Protocol Specification (`EFI_TCG2_PROTOCOL` — `GetCapability`, `SubmitCommand`, `HashLogExtendEvent`).
* **EDK2 Availability:** **Requires `-D TPM2_ENABLE=TRUE` (Included in QEMU Prebuilts).** Upstream QEMU prebuilt firmware (`edk2-aarch64-code.fd` and `edk2-x86_64-code.fd`) compiles `ArmVirtQemu` / `OvmfPkg` with `TPM2_ENABLE=TRUE` (`SecurityPkg/Tcg/Tcg2Dxe/Tcg2Dxe.inf`). Note: on `aarch64` `ArmVirtQemu`, `Tcg2Dxe` binds cleanly to QEMU's `tpm-tis-device` (MMIO) when `swtpm` is attached!
* **QEMU Hardware:** Start `swtpm socket --tpm2 --tpmstate dir=/tmp/tpm --ctrl type=unixio,path=/tmp/swtpm-sock` and pass `-chardev socket,id=chrtpm,path=/tmp/swtpm-sock -tpmdev emulator,id=tpm0,chardev=chrtpm -device tpm-tis-device,tpmdev=tpm0` (on `aarch64` `virt`) or `-device tpm-tis,tpmdev=tpm0` (on `x86_64` `q35`).
* **Rust Crate Coverage:** `uefi::proto::tcg::v2::Tcg` is wrapped in `uefi` (`submit_command` supported)!

---

## Domain 6: Audio, Emulation, CPU Traps & Simulation Engines

### `2-2-efi-uart-synth`
* **UEFI Spec:** §12.8 (`EFI_SERIAL_IO_PROTOCOL` — `Read`, `Write`, `SetAttributes`, `GetControl`).
* **EDK2 Availability:** **OOTB (Both).**
* **QEMU Hardware:** Pass `-serial stdio -serial unix:/tmp/efi-midi.sock,server,nowait` so handle #1 is a dedicated binary MIDI pipe isolated from console logs.
* **Rust Crate Coverage:** `uefi::proto::console::serial::Serial` is wrapped in `uefi`.

### `6-3-efi-regex-golf`
* **UEFI Spec:** §37.4 (`EFI_REGULAR_EXPRESSION_PROTOCOL` — `MatchString`, `GetInfo`).
* **EDK2 Availability:** **Upstream `.inf` Only (Omitted in Stock QEMU Builds).** EDK2 provides `MdeModulePkg/Universal/RegularExpressionDxe/RegularExpressionDxe.inf` (backed by Oniguruma), **but it is omitted from default `ArmVirtQemu.dsc` and `OvmfPkg*.dsc`** (it is normally pulled in only by `RedfishPkg` / `HiiDatabase` builds with regex enabled).
  * **Recommendation:** Keep your `#![no_std]` regex/glob engine in `lib.rs` as the automatic runtime fallback when `LocateProtocol(&RegularExpressionProtocol::GUID)` returns `NOT_FOUND`, and test the native DXE path by adding `RegularExpressionDxe.inf` to a custom `.fd` if desired.
* **QEMU Hardware:** Standard `-M virt` or `-M q35`.
* **Rust Crate Coverage:** `EFI_REGULAR_EXPRESSION_PROTOCOL` (`b3f7e45a-7e94-4b5f-866b-40dbca371d13`) requires a custom `#[repr(C)]` FFI struct.

### `8-2-acpi-theremin-efi`
* **UEFI Spec:** §12.3 (`EFI_SIMPLE_TEXT_INPUT_EX_PROTOCOL` — `ReadKeyStrokeEx`, `SetState` for `NumLock`/`CapsLock`/`ScrollLock` LEDs, `RegisterKeyNotify`), §12.5 (`EFI_ABSOLUTE_POINTER_PROTOCOL`), §7.1 (`CreateEvent`, `SetTimer`, `RaiseTPL`), §14.4 (`PciIo` for `virtio-sound`).
* **EDK2 Availability:** **OOTB (Both).** `ConSplitterDxe` and `UsbKbDxe` implement `SimpleTextInputEx` (including `SetState` LED toggle updates) on both architectures.
* **QEMU Hardware:** `-device qemu-xhci -device usb-kbd -device usb-tablet -audiodev coreaudio,id=snd0 -device virtio-sound-pci,audiodev=snd0`.
* **Rust Crate Coverage:** `uefi::proto::console::text::InputEx` (or `uefi_raw::protocol::console::SimpleTextInputExProtocol`) and `uefi::boot::set_timer` are available.

### `1-3-efi-march-rs`
* **UEFI Spec:** PI Spec Vol. 2 §13 (`EFI_MP_SERVICES_PROTOCOL` — `GetNumberOfProcessors`, `StartupAllAPs`, `StartupThisAP`).
* **EDK2 Availability:** **OOTB (Both).** Provided by `UefiCpuPkg/CpuDxe` on `x86_64` and `ArmPkg/Drivers/CpuDxe` (backed by `MpInitLib` / PSCI `CPU_ON`) on `aarch64` `ArmVirtQemu`.
* **QEMU Hardware:** Pass `-smp 4` (or `-smp 8`) on `-M virt -accel hvf` or `-M q35`.
* **Rust Crate Coverage:** `uefi::proto::pi::mp::MpServices` is wrapped in `uefi`!

### `0-1-sg1000-efi`
* **UEFI Spec:** §12.9 (`GOP`), §17.2 (`EFI_USB_IO_PROTOCOL` boot keyboard `0x03/0x01/0x01`), §13.4 (`EFI_SIMPLE_FILE_SYSTEM_PROTOCOL`), §7.5 (`SetWatchdogTimer`), §8.2 (`NVRAM`).
* **EDK2 Availability:** **OOTB (Both).**
* **QEMU Hardware:** `-device virtio-gpu-pci -device qemu-xhci -device usb-kbd -drive format=raw,file=fat:rw:esp`.
* **Rust Crate Coverage:** Full high-level wrappers in `uefi`.

### `1-6-efi-tracker-rs`
* **UEFI Spec:** §14.4 (`EFI_PCI_IO_PROTOCOL` — `Pci.Read`, `Mem.Read`/`Mem.Write`, `AllocateBuffer`, `Map`), VirtIO 1.1+ §5.14 (`virtio-sound` PCI `1AF4:1059`).
* **EDK2 Availability:** **Custom Bare-Metal Driver (OOTB PCI Bus).** EDK2 has no `VirtioSoundDxe`; `PciBusDxe` exposes `EFI_PCI_IO_PROTOCOL` on the `virtio-sound-pci` handle for your Rust driver to claim.
* **QEMU Hardware:** `-audiodev coreaudio,id=snd0 -device virtio-sound-pci,audiodev=snd0` (works natively on macOS Apple Silicon QEMU `11.2.0` on both `aarch64` and `x86_64`).
* **Rust Crate Coverage:** `uefi::proto::pci::PciIo` is wrapped in `uefi`; VirtIO PCI capability structs and Virtqueue ring layouts are custom `#[repr(C)]`.

### `9-1-efi-virtgpu-blitter`
* **UEFI Spec:** §14.4 (`EFI_PCI_IO_PROTOCOL`), §7.3 (`DisconnectController` / `ConnectController` to release EDK2's `VirtioGpuDxe`), VirtIO 1.1+ §5.7 (`virtio-gpu` `1AF4:1050`).
* **EDK2 Availability:** **Custom Bare-Metal Driver (OOTB PCI Bus).** Disconnect `OvmfPkg/VirtioGpuDxe/VirtioGpu.inf` from the `1AF4:1050` handle before claiming `PciIo` exclusively, and reconnect it on exit.
* **QEMU Hardware:** `-device virtio-gpu-pci` (supports `controlq` 2D resources and `cursorq` hardware cursor plane on both `aarch64` and `x86_64`).
* **Rust Crate Coverage:** `uefi::proto::pci::PciIo` and `uefi::boot::disconnect_controller` are wrapped in `uefi`.

### `3-3-fault-synth-efi`
* **UEFI Spec:** PI Spec Vol. 2 (`EFI_CPU_ARCH_PROTOCOL::RegisterInterruptHandler`), §18.2 (`EFI_DEBUG_SUPPORT_PROTOCOL`), §12.9 (`GOP`).
* **EDK2 Availability:** **Use `EFI_CPU_ARCH_PROTOCOL` on Both (`DebugSupport` is `x86_64`-only in stock builds).** On `aarch64` (`ArmVirtQemu`), `ArmPkg/Drivers/CpuDxe` implements `EFI_CPU_ARCH_PROTOCOL::RegisterInterruptHandler` for synchronous exceptions (`EXCEPT_AARCH64_SYNCHRONOUS_EXCEPTIONS`), passing `EFI_SYSTEM_CONTEXT_AARCH64` (`X0..X30`, `ELR`, `SPSR`, `ESR`, `FAR`) directly to your callback!
* **QEMU Hardware:** Standard `-M virt -accel hvf` or `-M q35`.
* **Rust Crate Coverage:** `EFI_CPU_ARCH_PROTOCOL` (`26baccb1-6f42-11d4-bce7-0080c73c8881`) and `EFI_SYSTEM_CONTEXT_AARCH64` / `X64` require custom `#[repr(C)]` FFI definitions.

### `0-0-efi-gameshark`
* **UEFI Spec:** §14.4 (`EFI_PCI_IO_PROTOCOL` — `GetBarAttributes`, `Mem.Read`, `Mem.Write`), §8.2 (`NVRAM`), §12.9 (`GOP`).
* **EDK2 Availability:** **OOTB (Both).** `PciBusDxe` automatically assigns 64-bit prefetchable MMIO space to `ivshmem-plain` BAR 2 (`1AF4:1110`) on both `ArmVirtQemu` and `OvmfPkg`.
* **QEMU Hardware:** `-object memory-backend-file,size=16M,share=on,mem-path=/tmp/efi-jtag-bus.bin,id=bus -device ivshmem-plain,memdev=bus` (works identically across two QEMU instances on macOS).
* **Rust Crate Coverage:** `uefi::proto::pci::PciIo` is wrapped in `uefi`.

### `6-1-mmu-pinball-efi`
* **UEFI Spec:** §7.2 (`EFI_MEMORY_ATTRIBUTE_PROTOCOL` — `SetMemoryAttributes`, `ClearMemoryAttributes` with `EFI_MEMORY_RP`), PI Spec Vol. 2 (`EFI_CPU_ARCH_PROTOCOL::RegisterInterruptHandler`).
* **EDK2 Availability:** **OOTB (Both — `edk2-stable202608`).** `EFI_MEMORY_ATTRIBUTE_PROTOCOL` is natively supported in `ArmVirtQemu` (`edk2-stable202502`+) and `OvmfPkg`. Pair it with `EFI_CPU_ARCH_PROTOCOL::RegisterInterruptHandler` to catch Data Aborts (`FAR` / `ELR` on `aarch64`) and Page Faults (`CR2` / `RIP` on `x86_64`) without needing `DebugSupportDxe`.
* **QEMU Hardware:** Standard `-M virt -accel hvf` or `-M q35`.
* **Rust Crate Coverage:** `uefi_raw::protocol::memory_protection::MemoryAttributeProtocol` exists in `uefi-raw`; `EFI_CPU_ARCH_PROTOCOL` is a custom `#[repr(C)]` FFI struct.

### `0-2-backplane-efi`
* **UEFI Spec:** §12.9 (`GOP`), §17.2 (`UsbIo` tablet/kbd), §13.4 (`EFI_SIMPLE_FILE_SYSTEM_PROTOCOL`), §8.2 (`NVRAM`).
* **EDK2 Availability:** **OOTB (Both).**
* **QEMU Hardware:** Standard `-M virt -accel hvf` or `-M q35` with a writable raw FAT32 disk image (`esp.img`) if saving benches via `DocumentStore` inside the guest.
* **Rust Crate Coverage:** Full high-level wrappers in `uefi`.
