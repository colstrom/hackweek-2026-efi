# Homebrew QEMU Multi-Architecture & Firmware Matrix

> *Fast local testbed recipes on macOS (`Apple Silicon`) for every target architecture in your hardware collection—allowing rapid edit-compile-boot loops before dealing with physical UART cables, SD card swaps, and slow enterprise POST cycles.*

---

## 1. Quick-Reference Target Matrix

| Physical Hardware Match | Homebrew QEMU Binary | Firmware Stack | Rust Target Triple | Boot Payload Format |
| :--- | :--- | :--- | :--- | :--- |
| **Apple Silicon / RK3588 / Pi 4** | `qemu-system-aarch64` (`-accel hvf`) | TianoCore EDK2 (`edk2-aarch64-code.fd`) | `aarch64-unknown-uefi` *(Tier 2)* | `/EFI/BOOT/BOOTAA64.EFI` (PE32+) |
| **HP Z640 / SuperMicro X9** | `qemu-system-x86_64` (`tcg`) | TianoCore EDK2 (`edk2-x86_64-code.fd`) | `x86_64-unknown-uefi` *(Tier 2)* | `/EFI/BOOT/BOOTX64.EFI` (PE32+) |
| **2006–2008 32-bit EFI PCs** | `qemu-system-i386` (`tcg`) | TianoCore EDK2 (`edk2-i386-code.fd`) | `i686-unknown-uefi` *(Tier 2)* | `/EFI/BOOT/BOOTIA32.EFI` (PE32) |
| **StarFive VF2 / Milk-V Jupiter** | `qemu-system-riscv64` (`tcg`) | TianoCore EDK2 (`edk2-riscv-code.fd`) | `riscv64gc-unknown-uefi.json` | `/EFI/BOOT/BOOTRISCV64.EFI` (PE32+) |
| **ODROID-XU4 (`armv7`)** | `qemu-system-arm` (`tcg`) | TianoCore EDK2 (`edk2-arm-code.fd`) or U-Boot | `armv7a-unknown-uefi.json` | `/EFI/BOOT/BOOTARM.EFI` (PE32) |
| **Aerohive AP120 (`25×` Box)** | `qemu-system-mips` (`tcg`) | Direct `-kernel` ELF / U-Boot | `mips-unknown-none` *(Tier 3)* | Raw big-endian `ELF32` |
| **Sun UltraSPARC T2+** | `qemu-system-sparc64` (`tcg`) | OpenBIOS (IEEE 1275 Open Firmware) | `sparc64-unknown-none` *(Tier 3)* | Raw big-endian `ELF64` (`ok` prompt) |
| **IBM POWER5 / POWER6 / POWER7** | `qemu-system-ppc64` (`tcg`) | SLOF (IEEE 1275 Open Firmware) | `powerpc64-unknown-none` *(Tier 3)* | Raw big-endian `ELF64` (`0 >` prompt) |
| **DEC Alpha *(RIP Stolen Box)*** | `qemu-system-alpha` (`tcg`) | SRM Console (`palcode-clipper`) | `alpha-unknown-none` *(custom)* | Raw `ELF64` (`>>>` prompt) |
| **HP Integrity (`ia64`)** | *(Removed in QEMU 2.11)* | — | — | Requires HP `Ski` simulator or real iron |

*(Note: Homebrew stores prebuilt EDK2 firmware images in `/opt/homebrew/share/qemu/`. Always copy the `*-vars.fd` template to a local writable file before passing `if=pflash,unit=1`.)*

---

## 2. UEFI Targets (EDK2 `pflash` + Virtual FAT ESP)

All five UEFI architectures below share the exact same `fb-ui` + `efi-shell` codebase and support `-device virtio-gpu-pci`, `-device qemu-xhci`, `-device usb-kbd`, `-device usb-tablet`, and `-serial stdio`.

### A. `aarch64` (`-accel hvf` — Fastest Daily Driver)
```sh
qemu-system-aarch64 \
  -M virt -cpu host -accel hvf -smp 4 -m 1G \
  -drive if=pflash,format=raw,unit=0,readonly=on,file=/opt/homebrew/share/qemu/edk2-aarch64-code.fd \
  -drive if=pflash,format=raw,unit=1,file=./AAVMF_VARS.fd \
  -drive format=raw,file=fat:rw:esp/ \
  -device virtio-gpu-pci \
  -device qemu-xhci -device usb-kbd -device usb-tablet \
  -serial stdio
```

### B. `x86_64` (`q35` — Matches HP Z640 / SuperMicro X9)
```sh
qemu-system-x86_64 \
  -M q35 -smp 4 -m 1G \
  -drive if=pflash,format=raw,unit=0,readonly=on,file=/opt/homebrew/share/qemu/edk2-x86_64-code.fd \
  -drive if=pflash,format=raw,unit=1,file=./OVMF_VARS.fd \
  -drive format=raw,file=fat:rw:esp/ \
  -device virtio-gpu-pci \
  -device qemu-xhci -device usb-kbd -device usb-tablet \
  -audiodev coreaudio,id=snd0 -machine pcspk-audiodev=snd0 \
  -serial stdio
```

### C. `riscv64` (`virt` — Matches VisionFive 2 / Milk-V Jupiter)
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

### D. `arm` 32-Bit (`virt` — Matches ODROID-XU4 `BOOTARM.EFI`)
```sh
qemu-system-arm \
  -M virt -cpu cortex-a15 -smp 2 -m 512M \
  -drive if=pflash,format=raw,unit=0,readonly=on,file=/opt/homebrew/share/qemu/edk2-arm-code.fd \
  -drive if=pflash,format=raw,unit=1,file=./ARM_VARS.fd \
  -drive format=raw,file=fat:rw:esp/ \
  -device virtio-gpu-pci \
  -device qemu-xhci -device usb-kbd -device usb-tablet \
  -serial stdio
```

### E. `i386` 32-Bit x86 (`q35` — Matches Early 2006–2008 `BOOTIA32.EFI` Gear)
```sh
qemu-system-i386 \
  -M q35 -m 512M \
  -drive if=pflash,format=raw,unit=0,readonly=on,file=/opt/homebrew/share/qemu/edk2-i386-code.fd \
  -drive if=pflash,format=raw,unit=1,file=./IA32_VARS.fd \
  -drive format=raw,file=fat:rw:esp/ \
  -device virtio-gpu-pci \
  -device qemu-xhci -device usb-kbd -device usb-tablet \
  -serial stdio
```

---

## 3. Pre-UEFI & Embedded Targets (`OpenBoot`, `SLOF`, `SRM`, `MIPS`)

These targets test `#![no_std]` `fb-ui` portability (big-endian byte order, non-GOP framebuffers, and Open Firmware / SRM client interfaces) without booting an OS.

### A. `sparc64` (`sun4u` — OpenBIOS `ok` Prompt, Matches UltraSPARC T2+)
```sh
qemu-system-sparc64 \
  -M sun4u -m 512M \
  -kernel target/sparc64-unknown-none/release/openboot-app \
  -nographic
```
* **Console:** Drops into OpenBIOS (`ok` prompt) or boots the ELF64 kernel directly over serial (`TTYA`).
* **Graphics Mode:** Omit `-nographic` to expose a `1024×768` OpenBIOS framebuffer node in the device tree.

### B. `ppc64` (`pseries` — SLOF Open Firmware `0 >` Prompt, Matches IBM POWER)
```sh
qemu-system-ppc64 \
  -M pseries -cpu POWER9 -smp 4 -m 1G \
  -kernel target/powerpc64-unknown-none/release/of-app \
  -nographic
```
* **Console:** Boots via IBM's **SLOF** (Slimline Open Firmware), exposing the exact IEEE 1275 client interface (`r5`) and RTAS services used on real POWER hardware.
* **Graphics Mode:** Omit `-nographic` to attach a VGA/Boehm framebuffer discoverable via the Open Firmware device tree.

### C. `alpha` (`clipper` — SRM Console `>>>` Prompt, Matches DEC Alpha)
```sh
qemu-system-alpha \
  -M clipper -smp 2 -m 512M \
  -kernel target/alpha-unknown-none/release/srm-app \
  -nographic
```
* **Console:** Boots via QEMU's built-in `palcode-clipper` SRM firmware (`16550` COM1 UART at `0x3F8` behind Tsunami PCI/ISA bridge).

### D. `mips` (`malta` — Big-Endian MIPS32, Matches Aerohive AP120)
```sh
qemu-system-mips \
  -M malta -cpu 24Kc -m 128M \
  -kernel target/mips-unknown-none/release/mips-app \
  -nographic
```
* **Console:** Emulates a big-endian `MIPS 24Kc` with `128 MB` RAM and a `16550` UART on `-serial stdio`—ideal for testing `3-4-tty-wolf` half-block rendering and big-endian network packet codecs before TFTP-booting onto an AP120.

---

## 4. Reusable QEMU Device Snippets for Catalog Add-Ons

Append these flags to any of the UEFI commands in Section 2 when testing specialized protocols:

| Catalog Project(s) | QEMU Device Flags |
| :--- | :--- |
| **`0-0-efi-gameshark`** (`ivshmem` BAR 2) | `-object memory-backend-file,size=16M,share=on,mem-path=/tmp/efi-jtag-bus.bin,id=bus -device ivshmem-plain,memdev=bus` |
| **`1-6-efi-tracker-rs`** (`virtio-sound`) | `-audiodev coreaudio,id=snd0 -device virtio-sound-pci,audiodev=snd0` |
| **`2-2-efi-uart-synth` / `8-5-efi-serial-ppp-doom`** | `-serial stdio -serial unix:/tmp/uefi-aux.sock,server,nowait` |
| **`4-2-tpm-hellraiser-efi`** (`swtpm` TPM 2.0) | `-chardev socket,id=chrtpm,path=/tmp/swtpm-sock -tpmdev emulator,id=tpm0,chardev=chrtpm -device tpm-tis-device,tpmdev=tpm0` *(use `tpm-tis` on `x86_64`)* |
| **`4-3-efi-lava-lamp` / `8-3-efi-ramdisk-tarot`** | `-object rng-random,id=rng0,filename=/dev/urandom -device virtio-rng-pci,rng=rng0` |
| **`6-2-efi-numbers-station`** (UDP Multicast) | `-device virtio-net-pci,netdev=lan0 -netdev socket,id=lan0,mcast=230.0.0.1:1234` |
| **`6-4-efi-tape-deck`** (`virtio-scsi` LUN 1) | `-device virtio-scsi-pci,id=scsi0 -drive if=none,id=tape0,format=raw,file=tape.img -device scsi-hd,bus=scsi0.0,lun=1,drive=tape0` |
| **`7-3-nvme-polygraph-efi`** (Scratch NVMe) | `-drive if=none,id=nvme0,format=raw,file=nvme.img -device nvme,serial=DEADCAFEEFI01,drive=nvme0` |
| **`8-1-efi-vnc-parasite`** (Port Forward) | `-device virtio-net-pci,netdev=u0 -netdev user,id=u0,hostfwd=tcp::5901-:5900` |
| **`9-3-efi-pxe-cast`** (Built-in TFTP Server) | `-device virtio-net-pci,netdev=u0 -netdev user,id=u0,tftp=target/dist/tftp` |
