# Aerohive AP120 Bare-Metal MIPS Field Guide

> *Turning a box of enterprise Wi-Fi access points (**Atheros AR7161**, 680 MHz `MIPS 24K`) into a PoE-powered bare-metal `#![no_std]` Rust cluster.*

---

## 1. Hardware Specifications (`Atheros AR7161`)

* **CPU Core:** MIPS 24Kc (`680 MHz`, **Big-Endian `mips-unknown-none`**, 32-bit, no hardware FPU).
* **Memory & Storage:** `128 MB` DDR2 RAM (`0x8000_0000` cached `KSEG0` / `0xA000_0000` uncached `KSEG1`), `32 MB` SPI NOR flash.
* **Networking & Power:** `1× Gigabit Ethernet` (PoE `802.3af` powered—one PoE switch powers the entire stack with zero wall warts).
* **Console & Peripherals:**
  * **RJ45 Serial Console:** `9600 baud, 8N1` (`3.3V` RS-232/TTL levels—standard Cisco-style rollover RJ45 console cable).
  * **Front RGB Status LEDs:** GPIO-driven multi-color status LEDs visible from across a room.
  * **Discrete Hardware TPM:** Onboard Trusted Platform Module wired to the AR7161 bus.
* **Firmware:** Vendor **U-Boot** (not UEFI; MIPS is not a UEFI architecture, so target `#![no_std]` bare-metal ELF/flat binaries).

---

## 2. U-Boot Serial & TFTP Netboot Workflow

Because you have 25 identical units, **never flash SPI during iteration**—TFTP-boot raw Rust binaries straight into DRAM over PoE Ethernet:

1. **Connect Serial (`9600 8N1`):** Break into the U-Boot prompt during boot (common Aerohive U-Boot passwords if locked: `AhNf?d@ta06` or `administrator`).
2. **Netboot Raw Rust Binary into DRAM:**
   ```text
   setenv ipaddr 192.168.1.50
   setenv serverip 192.168.1.1
   tftpboot 0x81000000 ap120-payload.bin
   go 0x81000000
   ```
3. **Permanent Auto-Boot (Once Stable):** Overwrite the `bootcmd` environment variable (`setenv bootcmd 'tftpboot 0x81000000 node.bin; go 0x81000000'; saveenv`) so every AP120 in the box automatically pulls the latest Rust binary from your Mac's TFTP server whenever you power on the PoE switch.

---

## 3. AR7161 Bare-Metal MMIO Map (`KSEG1` Uncached `0xB800_0000`)

| Peripheral | Base Address (`KSEG1`) | Key Registers / Notes |
| :--- | :--- | :--- |
| **UART (16550-compatible)** | `0xB802_0000` | `THR`/`RBR` at `+0x00` (word-aligned `u32` stride!), `LSR` at `+0x14` (`0x20` = TX empty) |
| **GPIO Controller** | `0xB804_0000` | `OE` (`+0x00`), `IN` (`+0x04`), `OUT` (`+0x08`), `SET` (`+0x0C`), `CLEAR` (`+0x10`) — drives front RGB LEDs |
| **Reset / Watchdog** | `0xB806_0000` | `WDOG_CTRL` (`+0x08`), `WDOG_TIMER` (`+0x0C`), `FULL_RESET` (`+0x1C`, bit 24) |
| **Gigabit MAC (`GE0`)** | `0xB900_0000` | MII/RGMII DMA rings for raw Ethernet / UDP broadcast packets |

### Minimal Rust Target & Entry (`mips-unknown-none`)
* Build with `cargo build --target mips-unknown-none -Z build-std=core` and flatten with `rust-objcopy -O binary target/mips-unknown-none/release/app ap120-payload.bin`.
* Link `.text.boot` at `0x8100_0000`, set `$sp` to top of scratch RAM (`0x87F0_0000`), zero `.bss`, and jump to `rust_main()`.

---

## 4. Cursed Cluster & Catalog Crossovers (`25×` Nodes)

1. **Physical `6-2-efi-numbers-station` (25-Node Firefly Wall):**
   * Stack all 25 AP120s with front LEDs facing out on a PoE switch.
   * Run the Kuramoto coupled-oscillator core from `6-2-efi-numbers-station` over raw UDP broadcast frames—watch 25 ceiling-mount APs organically synchronize their pulsing LED colors without a central controller.
2. **25-Pixel Physical Matrix (`9-3-efi-pxe-cast` / `5-1-efi-ether-forge`):**
   * Treat the 25 AP120s as a `5×5` physical RGB pixel grid (`192.168.1.101..125`), driven by raw Layer-2 Ethernet frames (`EtherType 0x88B5`) or UDP packets sent from an **HP Z640** running `efi-ether-forge` in UEFI.
3. **`3-4-tty-wolf-efi` & `8-5-efi-serial-ppp-doom` over RJ45 Serial:**
   * Port `fb-ui`'s `'▀'`/`'▄'` half-block raycaster or SLIP IPv4/ICMP responder directly onto the AR7161 `16550` UART (`0xB802_0000`)—turning a \$6 AP into a headless serial Doom box or pingable SLIP node.
4. **`4-2-tpm-hellraiser-efi` (Bare-Metal Hardware TPM):**
   * Poke the onboard TPM chip directly from `#![no_std]` MIPS code without any OS TSS stack in the way.
