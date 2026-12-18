# ODROID-XU4 Bare-Metal Rust UEFI Field Guide

> *Companion reference for bringing up `#![no_std]` Rust UEFI experiments (`fb-ui` + `efi-shell`) on a 2015 Hardkernel **ODROID-XU4** (Samsung Exynos 5422, 32-bit `armv7`) via mainline U-Boot `EFI_LOADER`.*

---

## 1. Hardware & Electrical Safety Checklist

* **Board & SoC:** ODROID-XU4 — Samsung Exynos 5422 (`4× Cortex-A15` + `4× Cortex-A7` big.LITTLE, strictly **32-bit ARMv7-A**, 2 GB LPDDR3 RAM, no PCIe root complex).
* **Power Supply:** `5V / 4A` barrel jack (`5.5mm` outer / `2.1mm` inner, center-positive). Do not attempt to power the XU4 over USB.
* **Boot Mode Switch:** Physical 2-position slide switch next to the microSD slot (`SD` vs. `eMMC`). Flip to **`SD`** so all firmware/bootloader experiments stay isolated on a removable microSD card.
* **CRITICAL — 1.8V UART Logic Levels:**
  * The 4-pin debug UART header uses **1.8V LVTTL** signals (`Pin 1: 1.8V VIO`, `Pin 2: TXD`, `Pin 3: RXD`, `Pin 4: GND`).
  * **Never** connect a standard 3.3V or 5V USB-to-TTL serial adapter directly—it can permanently damage the SoC's UART pins. Use Hardkernel's official USB-UART kit or a 1.8V-capable voltage level shifter (`115200 8N1`).
* **CloudShell Enclosure Bonus Hardware:**
  * Includes a `320×240` SPI TFT LCD (`ILI9340` controller) wired to the XU4's GPIO/SPI header (`Exynos SPI1` MMIO base `0x12D30000`) plus a USB 3.0-to-SATA bridge (`JMS561`/`JMS578`).

---

## 2. Mainline U-Boot `EFI_LOADER` microSD Layout

Hardkernel's original 2015–2017 vendor U-Boot predates modern UEFI `EFI_LOADER`. Flash a modern **mainline U-Boot** (`odroid-xu3_defconfig`, which supports both XU3 and XU4) onto a microSD card using Exynos's fixed raw-sector boot offsets:

| Component | microSD Sector Offset (`512B` sectors) | Byte Offset | Notes |
| :--- | :--- | :--- | :--- |
| **MBR / Partition Table** | Sector `0` | `0x000000` | Start Partition 1 at sector `4096` (`2 MiB`) to leave room for boot blobs |
| **`bl1.bin.hardkernel`** | Sector `1` (`seek=1`) | `0x000200` | Signed Exynos Stage-1 bootloader |
| **`bl2.bin.hardkernel.720k_uboot`** | Sector `31` (`seek=31`) | `0x003E00` | Signed Exynos Stage-2 bootloader |
| **`u-boot.bin` (Mainline)** | Sector `63` (`seek=63`) | `0x007E00` | Built from mainline U-Boot `odroid-xu3_defconfig` |
| **`tzsw.bin.hardkernel`** | Sector `2111` (`seek=2111`) | `0x107E00` | TrustZone Secure World firmware |
| **U-Boot Environment** | Sector `2560` (`seek=2560`) | `0x140000` | Optional cleared/saved U-Boot env |
| **Partition 1 (`FAT32` ESP)** | Sector `4096+` | `0x200000+` | Place your compiled binary at **`/EFI/BOOT/BOOTARM.EFI`** |

### Example `dd` Flashing Commands (Linux / macOS)
```sh
# 1. Partition microSD with a FAT32 partition starting at sector 4096 (2 MiB)
# 2. Write signed Exynos blobs + mainline U-Boot to raw sectors:
sudo dd if=bl1.bin.hardkernel of=/dev/sdX conv=notrunc bs=512 seek=1
sudo dd if=bl2.bin.hardkernel.720k_uboot of=/dev/sdX conv=notrunc bs=512 seek=31
sudo dd if=u-boot.bin of=/dev/sdX conv=notrunc bs=512 seek=63
sudo dd if=tzsw.bin.hardkernel of=/dev/sdX conv=notrunc bs=512 seek=2111
sync
```

### Manual U-Boot `bootefi` Invocation (via 1.8V UART)
Mainline U-Boot's `distro_bootcmd` automatically searches Partition 1 for `/EFI/BOOT/BOOTARM.EFI`. To load arbitrary test binaries manually from the U-Boot prompt:
```text
U-Boot> fatload mmc 0:1 ${kernel_addr_r} cursed.efi
U-Boot> bootefi ${kernel_addr_r}
```

---

## 3. Rust 32-Bit ARM UEFI (`bootarm.efi`) Target Notes

Rust does not ship a built-in tier-1 `armv7-unknown-uefi` target. Cross-compiling for 32-bit ARM UEFI (`IMAGE_FILE_MACHINE_ARMNT`, PE32 subsystem `efi-application`) requires a custom JSON target spec (`armv7a-unknown-uefi.json`) built with `-Z build-std=core,alloc`:

```json
{
  "arch": "arm",
  "data-layout": "e-m:e-p:32:32-Fi8-i64:64-v128:64:128-a:0:32-n32-S64",
  "llvm-target": "armv7a-unknown-windows-msvc",
  "target-endian": "little",
  "target-pointer-width": "32",
  "target-c-int-width": "32",
  "os": "uefi",
  "env": "",
  "vendor": "unknown",
  "linker": "rust-lld",
  "linker-flavor": "lld-link",
  "features": "+v7,+vfp3,+neon,+thumb-mode",
  "relocation-model": "pic",
  "panic-strategy": "abort",
  "singlethread": true,
  "executables": true
}
```

### Architecture Adjustments for `fb-ui` & `efi-shell`
* **32-bit `usize` Validation:** Ensures no `fb-ui` / `efi-shell` struct or serialized header hardcodes `usize` where `u64` is expected by UEFI structs.
* **`FrameClock` Cycle Counter:** Add a `#[cfg(target_arch = "arm")]` branch alongside `aarch64` (`CNTVCT_EL0`) and `x86_64` (`RDTSC`) reading the 64-bit architectural virtual counter via `MRRC`:
  ```rust
  #[cfg(target_arch = "arm")]
  pub fn read_counter() -> u64 {
      let lo: u32;
      let hi: u32;
      unsafe {
          core::arch::asm!("mrrc p15, 1, {}, {}, c14", out(reg) lo, out(reg) hi, options(nomem, nostack));
      }
      ((hi as u64) << 32) | (lo as u64)
  }
  ```
* **NVRAM Persistence:** Mainline U-Boot stores non-volatile UEFI variables inside `/ubootefi.var` on the FAT32 ESP partition (`SimpleFileSystem`), making NVRAM variable testing completely safe and inspectable from a laptop card reader.

---

## 4. Downstream Catalog Triage (`ODROID-XU4` vs. `x86_64` PC vs. `QEMU`)

### Tier A — Works Cleanly on ODROID-XU4 (Mainline U-Boot `EFI_LOADER`)
U-Boot's clean-room UEFI implementation supports Boot Services, Runtime Services, `SimpleTextOutput`, `SerialIo`, `SimpleFileSystem`, `BlockIo`/`DiskIo`, `Rng`, `RamDisk`, `DevicePath`, `BootNext`, and optional HDMI `GOP` (`CONFIG_DM_VIDEO`).

| Project | Why It Works on XU4 | Practical Notes |
| :--- | :--- | :--- |
| **`3-4-tty-wolf-efi`** | Uses only `SimpleTextOutput` (`'▀'`/`'▄'` half-blocks) | Ideal first smoke test over the 1.8V UART serial console |
| **`8-5-efi-serial-ppp-doom`** | Uses `SerialIo` for SLIP IPv4/ICMP/UDP | Route SLIP packets over UART to your Mac without needing a NIC |
| **`2-2-efi-uart-synth`** | Uses `SerialIo` for `31,250`-baud MIDI | Pipe UART output to a USB-MIDI / CoreMIDI bridge |
| **`1-1-nvram-pet-efi`** | Uses `NVRAM` + `GetTime` (RTC) | Variables persist in `/ubootefi.var` on the SD card |
| **`1-5-nvram-vault-efi`** | Uses `NVRAM` + `chacha20poly1305` | Easy to inspect/reset by deleting `ubootefi.var` on host |
| **`3-1-sector-crawler-efi`** | Uses `BlockIo` + `DevicePath` | Enumerates SD card, eMMC, and USB mass storage handles |
| **`9-2-efi-disk-carver`** | Uses `DiskIo` / `DiskIo2` | U-Boot implements unaligned `DiskIo` reads over `BlockIo` |
| **`4-1-efi-mitosis`** | Uses `LoadedImage` + `SimpleFileSystem` + `LoadImage` | Real FAT32 SD card avoids QEMU `fat:rw:` write bugs |
| **`9-6-efi-boot-roulette`** | Uses `BootXXXX` + `BootNext` + `ResetType::WARM` | U-Boot `EFI_LOADER` honors `BootNext` across warm resets |
| **`4-3-efi-lava-lamp`** | Uses `EFI_RNG_PROTOCOL` + `no_std` SHA-256 | Backed by Exynos hardware RNG (uses built-in SHA-256 fallback) |
| **`8-3-efi-ramdisk-tarot`** | Uses `EFI_RAM_DISK_PROTOCOL` + `RNG` | U-Boot registers virtual disks and mounts FAT volumes |
| **`8-4-efivar-git-log`** | Uses `GetNextVariableName` + `GetMemoryMap` | Exposes U-Boot's clean-room memory map and `ubootefi.var` keys |
| **`8-7-efi-pe-quine-theater`** | Uses `LoadedImage` (`ImageBase`/`ImageSize`) | Add a compact 32-bit ARM/Thumb-2 opcode classifier |
| **`5-2-ghost-drive-efi`** | Installs custom `BlockIo` + `DevicePath` | `InstallMultipleProtocolInterfaces` + `ConnectController` works in U-Boot |
| **`0-1-sg1000-efi`** | `GOP` + `UsbIo` boot-kbd + `SimpleFileSystem` | Requires HDMI `DM_VIDEO` GOP enabled in U-Boot; great stress test for U-Boot's USB HID & stride |
| **`0-2-backplane-efi`** | `GOP` + `UsbIo` + `SimpleFileSystem` (`postcard`) | Same GOP/USB requirements as `sg1000-efi` |
| **`1-2-boot-ware-efi`** | `GOP` + `UsbIo` + `NVRAM` | Omit `x86_64` port `0x61` PC-speaker audio |
| **`1-4-melt-efi`** | `GOP` (`VideoToBuffer`) + `LoadImage`/`StartImage` | Verify `VideoToBuffer` performance on U-Boot's framebuffer |

---

### Tier B — Hardware/Firmware Snags on XU4 (Better on Real `x86_64` UEFI PC)
U-Boot is not TianoCore EDK2, and the Exynos 5422 lacks PCIe, ACPI, and SMP wake-up in U-Boot. Run these on an `x86_64` UEFI workstation (e.g., HP Z640) or QEMU:

| Project(s) | Blocker on ODROID-XU4 |
| :--- | :--- |
| **`7-4-acpi-xray-efi`**, **`3-2-silicon-terrarium-efi`**, **`9-4-efi-fpdt-archaeologist`** | XU4 boots via **Device Tree (`FDT`)**, not ACPI (`XSDT`, `MADT`, `DSDT`, and `FPDT` do not exist). |
| **`5-4-efi-bus-poker`**, **`7-6-root-bridge-scope`** | Exynos 5422 has **no PCIe root complex** (`PciIo` and `PciRootBridgeIo` are absent). |
| **`1-3-efi-march-rs`** | U-Boot runs single-core on the primary Cortex-A15 with secondary cores parked (`EFI_MP_SERVICES_PROTOCOL` absent). |
| **`2-3-bios-zork-efi` (Stage 1)**, **`5-3-glyph-virus-efi`** | U-Boot lacks EDK2's `FormBrowser2` / `HiiFont` rendering engine (Stage 2 GOP/Text renderer of `bios-zork-efi` *will* work). |
| **`6-5-efi-tls-orrery`**, **`7-1-efi-redfish-pong`**, **`7-5-seal-of-quality-efi`**, **`6-3-efi-regex-golf`** | Heavy optional EDK2 DXE drivers (`TlsDxe`, `RestJsonStructureDxe`, `Pkcs7VerifyDxe`, `RegularExpressionDxe`) are not part of U-Boot. |

---

### Tier C — Utterly Cursed Territory (QEMU-Only or Deep Silicon Hacks)

* **Strictly QEMU-Only (`0%` Real Hardware Survival):**
  * **`0-0-efi-gameshark`:** Requires QEMU's `ivshmem-plain` PCI BAR 2 (`1AF4:1110`) mapped across two hypervisor guests simultaneously.
  * **`1-6-efi-tracker-rs` & `9-1-efi-virtgpu-blitter`:** Custom bare-metal VirtIO 1.0+ PCI Virtqueue drivers (`virtio-sound-pci` / `virtio-gpu-pci`).
* **Maximum Cursedness on Real Hardware:**
  * **`6-1-mmu-pinball-efi` & `3-3-fault-synth-efi`:** U-Boot on ARMv7 uses 1 MB section page-table entries (`TTBR0`) and omits `MemoryAttributeProtocol`, requiring direct ARMv7 short-descriptor page-table manipulation + custom `0xFFFF0000` vector hooks. On `x86_64` OEM BIOS, locked `CpuArchProtocol` vectors force direct `IDTR` hijacking.
  * **`8-1-efi-vnc-parasite` & `9-5-efi-driver-hijack`:** Hooking `GOP->Blt` or `DisconnectController` on vendor GOP/USB drivers works on real UEFI hardware, though discrete GPU VBIOS GOP drivers may leave stale DMA state on disconnect.
  * **`4-4-capsule-loop-efi`:** Preserving 1 MB DRAM across `ResetType::WARM` works in OVMF (`q35`), whereas OEM PCs verify capsule signatures and scrub DRAM on reset.
  * **CloudShell Custom Mini-GOP (XU4 Bonus):** Bypassing U-Boot GOP altogether to drive the CloudShell's `320×240` `ILI9340` SPI LCD directly via Exynos `SPI1` MMIO registers (`0x12D30000`).

---

## 5. Recommended Bring-Up Order

1. **Extract Upstream Primitives First:** Land `Canvas` `stride` + `sub_canvas(Rect)`, full printable ASCII (`0x20..=0x7E`), `PinnedToken<T>`, and `DmaSlice<ALIGN>` in `fb-ui` and `efi-shell`.
2. **XU4 Smoke Test (`UART`):** Flash mainline U-Boot to microSD, connect via a **1.8V** UART adapter, and boot **`3-4-tty-wolf-efi`** (`BOOTARM.EFI`) over serial.
3. **XU4 Storage & NVRAM Test:** Verify `/ubootefi.var` persistence and `SimpleFileSystem` writes with **`1-1-nvram-pet-efi`** and **`4-1-efi-mitosis`**.
4. **XU4 HDMI GOP & USB HID Stress Test:** Enable `CONFIG_DM_VIDEO` in U-Boot and run **`0-1-sg1000-efi`** to pressure-test `Canvas` row stride and USB boot-keyboard polling on non-EDK2 firmware.
5. **Workstation (`x86_64`) Showcase:** Move to real `x86_64` hardware for **`1-3-efi-march-rs`** (`MpServices`), **`5-4-efi-bus-poker`** (SMBus/SPD), **`4-2-tpm-hellraiser-efi`** (`PCR 16`), and **`2-3-bios-zork-efi`**.
