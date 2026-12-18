# x86-64 Workstation & Server Field Guide (`HP Z640` + `SuperMicro X8/X9`)

> *Bare-metal UEFI reference for your Xeon fleet (Westmere → Broadwell), contrasting early AMI Aptio IV (`SuperMicro X9`, UEFI 2.3.1) against mature OEM workstation firmware (`HP Z640`, UEFI 2.4).*

---

## 1. Hardware & Firmware Contrast

| Attribute | SuperMicro X9 (Sandy / Ivy Bridge) | HP Z640 (Haswell / Broadwell) |
| :--- | :--- | :--- |
| **Chipset & CPU** | Intel C602 / Xeon E5 v1/v2 | Intel C612 / Xeon E5 v3/v4 (`M60 v02.62`) |
| **UEFI Generation** | UEFI `2.3.1` (Early AMI Aptio IV) | UEFI `2.4` (HP Custom Setup Engine) |
| **Page Protection (`W^X`)** | **None / Permissive** (`EfiLoaderCode` & data pages often `RWX`) | **Partial** (OEM runtime protections; stricter capsule/NVRAM checks) |
| **CPU Exception Hooks** | `EFI_CPU_ARCH_PROTOCOL` & `IDTR` wide open | OEM BIOS may lock `CpuArchProtocol` vectors (`IDTR` override needed) |
| **Out-of-Band / Serial** | Dedicated **IPMI / BMC** (`KCS` ports `0xCA2`/`0xCA3`) + COM1 | Rear physical **DB-9 `COM1`** (`0x3F8`) + AMT (on select SKUs) |
| **GPU / GOP Quirks** | Aspeed AST2300 VGA (`1024×768` / `1280×1024` GOP) | NVIDIA Quadro K2200 (`GM107`) — **pads `pixels_per_scan_line`** |
| **Storage & Security** | SATA / SAS HBAs, optional TPM 1.2 header | M.2 PCIe NVMe, Intel I218-LM GbE, discrete Infineon **TPM 1.2/2.0** |

---

## 2. Firmware Setup Checklist Before Booting

1. **HP Z640 (`F10` Computer Setup):**
   * **Secure Boot:** Disable Secure Boot (or enroll your own test `db` X.509 cert) for unsigned `.efi` binaries on USB FAT32.
   * **Network Stack:** Enable `UEFI IPv4 Network Stack` (`Intel I218-LM`) before running Domain 4 projects (`5-1`, `9-3`, `6-2`, `2-1`, `8-1`).
   * **TPM Mode:** Set discrete TPM to `TPM 2.0` mode before testing `4-2-tpm-hellraiser-efi`, and **restrict all extends strictly to debug `PCR 16`**.
2. **SuperMicro X9 (`Del` Setup):**
   * Set Boot Mode to **`UEFI`** (not `Dual` or `Legacy`) so `PciBusDxe` and `GraphicsOutput` initialize cleanly.
   * Remember: **Late-revision X8** boards (Westmere) have early UEFI `2.0/2.1` (some expose `EFI_UGA_DRAW_PROTOCOL` instead of GOP), whereas early X8 boards are Legacy BIOS only.

---

## 3. Best Catalog Matches by Chassis

### SuperMicro X9 (Peak "Wild West" UEFI 2.3.1)
* **`3-3-fault-synth-efi` & `6-1-mmu-pinball-efi`:** Early Aptio IV leaves `EFI_CPU_ARCH_PROTOCOL::RegisterInterruptHandler` and page tables unlocked—ideal for hardware `#DE`/`#UD` traps and `EFI_MEMORY_RP` page-fault pinball without fighting OEM SMM/IDT locks.
* **`0-3-debug-efi`:** Scratchpad code execution (`A` / `T` / `G`) works without tripping strict `W^X` NX faults.
* **`7-6-root-bridge-scope` (BMC Edition):** Probe real IPMI KCS I/O ports (`0xCA2` Data / `0xCA3` Status) alongside CMOS RTC (`0x70`/`0x71`) and xHCI `MFINDEX`.
* **`6-4-efi-tape-deck`:** Attach an unused SAS/SATA drive or USB mass-storage LUN to `EFI_EXT_SCSI_PASS_THRU_PROTOCOL`.

### HP Z640 (High-Core-Count Workstation Showcase)
* **`1-3-efi-march-rs`:** Dispatches raymarching tiles across all physical Xeon E5 cores via `EFI_MP_SERVICES_PROTOCOL::StartupAllAPs`.
* **`5-4-efi-bus-poker`:** Sweeps the real Intel C612 SMBus controller to read live **DDR4 RDIMM SPD EEPROMs** (`0x50..=0x57`) and thermal sensors.
* **`4-2-tpm-hellraiser-efi`:** Talks to the Z640's discrete Infineon TPM over `EFI_TCG2_PROTOCOL` (`PCR 16`).
* **`8-5-efi-serial-ppp-doom` & `2-2-efi-uart-synth`:** Uses the physical rear DB-9 `COM1` port for zero-NIC SLIP IPv4 (`ping`) or hardware MIDI.
* **`2-3-bios-zork-efi`:** Stage 1 (`FormBrowser2`) renders natively inside HP's custom setup browser chrome before breaking out into Stage 2 GOP.

---

## 4. Real-Hardware Gotchas

* **Quadro K2200 GOP Stride:** At `1920×1080` or `2560×1440`, NVIDIA's VBIOS GOP frequently sets `pixels_per_scan_line` larger than `horizontal_resolution`. Always use `Canvas` stride arithmetic or `gop.blt(BltOp::BufferToVideo)`.
* **HP SPI Flash NVRAM Quotas:** Cap persistent NVRAM saves (`1-1-nvram-pet-efi`, `1-5-nvram-vault-efi`) to `<= 4 KB`, flush only on user input, and keep larger saves on a USB FAT32 stick (`SimpleFileSystem`).
