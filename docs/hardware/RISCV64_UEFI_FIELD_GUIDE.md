# RISC-V (`riscv64gc`) Bare-Metal Rust UEFI Field Guide

> *Companion reference for bringing up `#![no_std]` Rust UEFI experiments (`fb-ui` + `efi-shell`) on 64-bit **RISC-V** (`riscv64gc`, `bootriscv64.efi`) across QEMU `RiscVVirt`, TianoCore EDK2, and OpenSBI + U-Boot `EFI_LOADER` SBCs.*

---

## 1. Recommended Hardware Targets

| Board | SoC & ISA | Approx. Price (CAD) | Firmware Stack | Standout Catalog Fits |
| :--- | :--- | :--- | :--- | :--- |
| **Milk-V Jupiter** *(Mini-ITX)* | SpacemiT M1/K1 (`8× X60`, `RVA22` + `RVV 1.0`) | ~$120–$170 | OpenSBI + U-Boot `EFI_LOADER` | Real PCIe slot + M.2 NVMe (`7-3-nvme-polygraph-efi`), 8-core `RVV` (`1-3-efi-march-rs`), desktop ATX form factor |
| **StarFive VisionFive 2** | StarFive JH7110 (`4× U74`, `RV64GC`) | ~$85–$120 | **TianoCore EDK2** + U-Boot `EFI_LOADER` | True `RISCV64` EDK2 DXE testing, dual GbE (`5-1-efi-ether-forge`), M.2 NVMe, `3.3V` UART |
| **Milk-V Duo S** | Sophgo SG2000 (`C906` `RV64GC` + `A53` switchable) | ~$20 | OpenSBI + U-Boot `EFI_LOADER` | Dirt-cheap `bootriscv64.efi` UART/SLIP (`8-5-efi-serial-ppp-doom`), `ubootefi.var` NVRAM toys, hardware RISC-V/ARM boot switch |

*(Note: Prices are approximate and vary depending on RAM configuration and Canadian distributor availability such as DigiKey Canada, Mouser, or AliExpress.)*

---

## 2. Rust `riscv64gc-unknown-uefi.json` Target Spec

Rust does not yet ship a built-in tier-1 `riscv64gc-unknown-uefi` target. Cross-compile `bootriscv64.efi` (`IMAGE_FILE_MACHINE_RISCV64`, PE32+ subsystem `efi-application`) using a custom JSON target spec with `-Z build-std=core,alloc`:

```json
{
  "arch": "riscv64",
  "code-model": "medium",
  "cpu": "generic-rv64",
  "data-layout": "e-m:e-p:64:64-i64:64-i128:128-n32:64-S128",
  "features": "+m,+a,+f,+d,+c",
  "llvm-target": "riscv64-unknown-windows-msvc",
  "linker": "rust-lld",
  "linker-flavor": "lld-link",
  "max-atomic-width": 64,
  "os": "uefi",
  "panic-strategy": "abort",
  "relocation-model": "pic",
  "singlethread": true,
  "target-c-int-width": "32",
  "target-endian": "little",
  "target-pointer-width": "64",
  "vendor": "unknown"
}
```

### Build Command
```sh
cargo build --release \
  --target riscv64gc-unknown-uefi.json \
  -Z build-std=core,alloc \
  -Z build-std-features=compiler-builtins-mem
```

---

## 3. Architecture Hooks for `fb-ui` & `efi-shell`

### `FrameClock` Hardware Counter (`rdtime`)
On RISC-V S-mode (where UEFI firmware and payloads execute), read the monotonic architectural `time` CSR via `rdtime` (frequency is published in the Device Tree `/cpus/timebase-frequency` node or calibrated via `boot::stall`):

```rust
#[cfg(target_arch = "riscv64")]
pub fn read_counter() -> u64 {
    let ticks: u64;
    unsafe {
        core::arch::asm!("rdtime {}", out(reg) ticks, options(nomem, nostack));
    }
    ticks
}
```

### CPU Exceptions (`EFI_CPU_ARCH_PROTOCOL` / `stvec`)
* **Under TianoCore EDK2 (`RiscVVirt` / VisionFive 2):** `CpuDxe` implements `EFI_CPU_ARCH_PROTOCOL::RegisterInterruptHandler` (`EFI_SYSTEM_CONTEXT_RISCV64` exposing `X0..X31`, `SEPC`, `SSTATUS`, `STVAL`, `SCAUSE`) for `3-3-fault-synth-efi` and `6-1-mmu-pinball-efi`.
* **Under OpenSBI + U-Boot:** U-Boot sets up a lightweight S-mode trap handler (`stvec`); inspect `scause` (`2` = Illegal Instruction, `13` = Load Page Fault) and advance `sepc` (`+2` for compressed `RVC` 16-bit instructions, `+4` for standard 32-bit instructions!).

---

## 4. Two Firmware Paths & Catalog Triage

### Path 1: TianoCore EDK2 (`QEMU RiscVVirt` & `StarFive VisionFive 2`)
* **What Works:** Full DXE driver stack (`SetupBrowserDxe`, `AcpiTableDxe`, `PciBusDxe`, `NvmExpressDxe`, `MpServices`, `SimpleFileSystem`, `BlockIo`/`DiskIo`, `RngDxe`).
* **Watch Out For:**
  * **No Legacy x86 Port I/O:** Like `aarch64`, `RootBridgeIo.Io.Read` is invalid on RISC-V—use MMIO (`Mem.Read`) exclusively.
  * **Compressed Instructions (`+c`):** When advancing `sepc` past a trapped instruction in `3-3-fault-synth-efi`, check bits `[1:0]` of the instruction halfword (`(insn & 0b11) != 0b11` means a 2-byte compressed instruction; `== 0b11` means a 4-byte instruction).
  * **HDMI GOP in Early Board Ports:** On real VisionFive 2 EDK2 builds, HDMI output can be picky about monitor EDID timings; keep `SerialIo` (`3.3V` UART at `115200 8N1`) enabled as a dual console (`3-4-tty-wolf-efi`, `0-3-debug-efi`).

### Path 2: OpenSBI + Mainline U-Boot `EFI_LOADER` (`Milk-V Jupiter` / `Duo S`)
* **Boot Filename:** Place your binary at `/EFI/BOOT/BOOTRISCV64.EFI` on the FAT32 boot partition (or load manually via `fatload mmc 0:1 ${kernel_addr_r} app.efi; bootefi ${kernel_addr_r}`).
* **Advantage Over XU4 U-Boot:** Unlike the 32-bit Exynos 5422, RISC-V boards like the **Milk-V Jupiter** have real **PCIe + M.2 NVMe** controllers initialized by U-Boot—so `PciIo`, `NvmExpressPassThru` (`7-3-nvme-polygraph-efi`), and PCIe GPUs work under U-Boot `EFI_LOADER`!
* **Same U-Boot Caveats:** No EDK2 HII `FormBrowser2` (`2-3-bios-zork-efi` Stage 1), no `HiiFont` (`5-3-glyph-virus-efi`), and NVRAM variables live in `/ubootefi.var` on the FAT partition.

---

## 5. QEMU `riscv64` Bring-Up Recipe (Before Buying Hardware)

Test your `riscv64gc-unknown-uefi` builds immediately on macOS using QEMU's `virt` machine and `RISCV_VIRT_CODE.fd`:

```sh
qemu-system-riscv64 \
  -M virt -smp 4 -m 1G \
  -drive if=pflash,format=raw,unit=0,readonly=on,file=/opt/homebrew/share/qemu/edk2-riscv-code.fd \
  -drive if=pflash,format=raw,unit=1,file=./RISCV_VARS.fd \
  -drive format=raw,file=fat:rw:esp/ \
  -device virtio-gpu-pci \
  -device qemu-xhci -device usb-kbd -device usb-tablet \
  -serial stdio
```

---

## 6. Historical Footnote: Alpha & Itanium Lineage

* **Itanium (`ia64`):** Intel created EFI 1.0 specifically for Itanium (`HP Integrity rx2600` / `zx2000`). Every convention in your codebase—PE32+ executables in firmware, `extern "efiapi"`, `EFI_SYSTEM_TABLE`, and Boot/Runtime Services—originated on `ia64`.
* **DEC Alpha (`alpha`):** Early Windows NT Alpha machines booted via **ARC firmware** (`setupldr` / PE/COFF binaries), the direct architectural predecessor to EFI, while UNIX/VMS Alpha boxes ran **SRM Console** (loading raw ELF binaries over `boot ewa0` TFTP much like OpenBoot on your UltraSPARC T2+).
