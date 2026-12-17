# Ideation Lineage & Batch Provenance

> *Historical record of how the 36-project downstream catalog (`0-0`..`9-6`) evolved across ideation batches—preserving the context and priming chains behind each blueprint so filenames do not have to carry chronological metadata permanently.*

---

## 1. Ideation Tracks

### Track 0 (Orthogonal) — Concept-First Projects (`0-0`..`0-3`)
* **Projects:** `0-0-efi-gameshark`, `0-1-sg1000-efi`, `0-2-backplane-efi`, `0-3-debug-efi`.
* **Formation Context:** Orthogonal to the chronological `1-*`..`9-*` protocol sweeps—each `0-*` entry started from a concrete external concept intended for UEFI from the outset (a two-VM GameShark, an SG-1000 console, a modular logic bench, or MS-DOS `DEBUG.COM`) and worked backward to figure out how firmware could support it. (Their deeper spec detail is simply a side-effect of proving that mapping early, rather than a permanent distinction.)
* **Architectural Impact:** Because these projects recreate complete environments rather than exercising a single protocol, all four converged on the exact same upstream gaps (`Canvas` sub-rect clipping & row stride, full printable ASCII glyphs, `DocumentStore` persistence, and `DmaSlice` alignment), proving the core extraction boundary for `fb-ui` and `efi-shell`.

### Track 1–9 — Protocol-First Sweeps (`1-1`..`9-6`)

Unlike Track 0, these batches started from specific UEFI protocols or hardware quirks and designed toys around them—progressing chronologically across two distinct phases:

#### Phase A: Core Hardware & Peripheral Extremes (Batches `1`–`3`)
* **Projects:**
  * *Batch 1:* `1-1-nvram-pet-efi`, `1-2-boot-ware-efi`, `1-3-efi-march-rs`, `1-4-melt-efi`, `1-5-nvram-vault-efi`, `1-6-efi-tracker-rs`
  * *Batch 2:* `2-1-efi-net-arcade`, `2-2-efi-uart-synth`, `2-3-bios-zork-efi`, `2-4-silicon-totem-efi`
  * *Batch 3:* `3-1-sector-crawler-efi`, `3-2-silicon-terrarium-efi`, `3-3-fault-synth-efi`, `3-4-tty-wolf-efi`
* **Formation Context:** Started directly from the primitives already proven in `hackweek-2026-efi` (`GOP`, `NVRAM`, `FrameClock`, `UsbTablet`) and pushed each one to an extreme (`nvram-pet` -> `nvram-vault`; `melt-efi` -> `boot-ware`), then systematically swept standard hardware protocols (`MP_SERVICES`, `PciIo` audio, `TCP4`, `SerialIo`, `HII`, `EDID`, `BlockIo`, `ACPI`, `CpuArch`).
* **Architectural Impact:** Nearly every project in Batches `1`–`3` uses DXE drivers compiled OOTB into stock EDK2 (`ArmVirtQemu` and `OvmfPkg`) and has high survival on real workstation hardware (`HP Z640`).

#### Phase B: Deep Spec-Mining, Protocol Hijacking & Meta-Orchestration (Batches `4`–`9`)
* **Projects:**
  * *Batch 4:* `4-1-efi-mitosis`, `4-2-tpm-hellraiser-efi`, `4-3-efi-lava-lamp`, `4-4-capsule-loop-efi`
  * *Batch 5:* `5-1-efi-ether-forge`, `5-2-ghost-drive-efi`, `5-3-glyph-virus-efi`, `5-4-efi-bus-poker`
  * *Batch 6:* `6-1-mmu-pinball-efi`, `6-2-efi-numbers-station`, `6-3-efi-regex-golf`, `6-4-efi-tape-deck`, `6-5-efi-tls-orrery`, `6-6-shell-rpg-efi`
  * *Batch 7:* `7-1-efi-redfish-pong`, `7-2-efi-launch-key`, `7-3-nvme-polygraph-efi`, `7-4-acpi-xray-efi`, `7-5-seal-of-quality-efi`, `7-6-root-bridge-scope`
  * *Batch 8:* `8-1-efi-vnc-parasite`, `8-2-acpi-theremin-efi`, `8-3-efi-ramdisk-tarot`, `8-4-efivar-git-log`, `8-5-efi-serial-ppp-doom`, `8-6-efi-unicode-collator`, `8-7-efi-pe-quine-theater`
  * *Batch 9:* `9-1-efi-virtgpu-blitter`, `9-2-efi-disk-carver`, `9-3-efi-pxe-cast`, `9-4-efi-fpdt-archaeologist`, `9-5-efi-driver-hijack`, `9-6-efi-boot-roulette`
* **Formation Context:** Once standard hardware protocols were covered, ideation shifted to (a) mining obscure UEFI 2.10+ DXE protocols (`RestJsonStructure`, `RegularExpression`, `UnicodeCollation2`, `RamDisk`, `FPDT`, `Capsule`, `SmartCardReader`, `Pkcs7Verify`) and (b) inverting the firmware relationship from *consuming* protocols to *publishing, hooking, or intercepting* them (`ghost-drive-efi`, `shell-rpg-efi`, `efi-vnc-parasite`, `efi-driver-hijack`, `efi-boot-roulette`).
* **Architectural Impact:** Exposed the boundary between stock QEMU prebuilt DXE drivers and optional upstream `.inf` modules, and converged on `9-6-efi-boot-roulette` as a meta-launcher unifying the catalog on a single ESP.

---

## 2. Cross-Batch Priming Chains

Earlier ideas visibly seeded later mutations across batches—reusing the same QEMU wiring trick or UEFI protocol seam while escalating the mechanism:

| Earlier Seed | Later Mutation | Mechanism Shift |
| :--- | :--- | :--- |
| **`1-1-nvram-pet-efi`** | **`4-4-capsule-loop-efi`** | Escalated cross-reboot persistence from 64 bytes of SPI flash (`NVRAM`) to 1 MB of volatile DRAM (`UpdateCapsule` `PERSIST_ACROSS_RESET`). |
| **`2-2-efi-uart-synth`** | **`8-5-efi-serial-ppp-doom`** | Reused the "2nd `-serial` Unix socket" pipe trick, upgrading from 3-byte MIDI messages to full RFC 1055 SLIP IPv4/ICMP/UDP packets. |
| **`3-1-sector-crawler-efi`** | **`9-2-efi-disk-carver`** | Stepped one abstraction layer up (`BlockIo` -> `DiskIo` / `DiskIo2`) to drop 512-byte sector alignment and scan arbitrary byte offsets. |
| **`3-2-silicon-terrarium-efi`** | **`7-4-acpi-xray-efi`** | Escalated from static `XSDT`/`MADT` header parsing to interactive `\_SB` ACPI namespace traversal and raw AML inspection (`ACPI_SDT`). |
| **`3-3-fault-synth-efi`** | **`6-1-mmu-pinball-efi`** | Reused the synchronous CPU exception hook (`CpuArch` / `DebugSupport`), shifting from `#DE`/`#UD` instruction traps to `EFI_MEMORY_RP` page faults. |
| **`4-1-efi-mitosis`** | **`8-7-efi-pe-quine-theater`** | Turned the `#![no_std]` PE32+ parser inward on `LoadedImage` in RAM without needing writable FAT32 disk access. |
| **`5-2-ghost-drive-efi`** | **`8-3-efi-ramdisk-tarot`** | Contrasted implementing custom `BlockIo` callbacks by hand vs. letting EDK2's native `RamDiskDxe` mount a synthesized FAT image. |
| **`5-2-ghost-drive-efi`** + **`6-6-shell-rpg-efi`** | **`9-5-efi-driver-hijack`** | Generalized protocol installation and custom Shell verbs into full `EFI_DRIVER_BINDING_PROTOCOL` (`Supported`/`Start`/`Stop`) handle possession. |
| **`1-6-efi-tracker-rs`** | **`9-1-efi-virtgpu-blitter`** | Reused the VirtIO 1.0+ PCI capability walker and DMA Virtqueue engine (`PciIo`) to drive 2D scanout surfaces and hardware cursor planes. |
