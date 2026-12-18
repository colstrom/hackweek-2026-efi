# Vintage Enterprise UNIX & Thin-Client Field Guide (`UltraSPARC T2+`, `IBM POWER`, `Sun Ray`)

> *Porting `#![no_std]` `fb-ui` rendering engines and network streamers onto pre-UEFI enterprise architectures: IEEE 1275 OpenBoot (`sparc64`), Open Firmware (`powerpc64`), and Sun Ray thin clients.*

---

## 1. Sun UltraSPARC T2+ (`Niagara 2` — 8 Cores / 64 Hardware Threads)

* **Architecture:** `sparc64` (SPARC V9, 64-bit Big-Endian, `sparc64-unknown-none`).
* **Firmware:** **OpenBoot PROM (OBP)** — IEEE 1275 Open Firmware (`ok` Forth prompt over serial `TTYA` `9600 8N1`).
* **How Bare-Metal Rust Boots:**
  * OpenBoot natively netboots **ELF64 SPARC binaries** over `BOOTP`/`TFTP` (`ok boot net`) or local disk (`ok boot disk`), passing the OpenBoot **Client Interface (`cif`)** entry-point function pointer in register `%o4`.
  * Through `cif`, `#![no_std]` Rust can call `write` (serial console), `finddevice`/`getprop` (walk the live OpenBoot device tree), `SUNW,start-cpu` (wake secondary strands), and map physical XVR framebuffer BARs.
* **Signature Project — `1-3-efi-march-rs` (64-Thread OpenBoot Raymarcher):**
  * Port the `#![no_std]` fixed-point SDF raymarcher from `1-3-efi-march-rs` onto `sparc64-unknown-none`.
  * Wake all **64 hardware strands** (`8 cores × 8 threads`) at the `ok` prompt to raymarch a 3D Mandelbulb in real time before an OS ever loads.

---

## 2. IBM POWER5 / POWER6 / POWER7 (Pre-Blade Rack Era)

* **Architecture:** `powerpc64` (Big-Endian `powerpc64-unknown-none`).
* **Firmware:** **Open Firmware (`OF`)** (`0 >` prompt) + **RTAS** (Run-Time Abstraction Services), or **SLOF / OPAL** on later POWER7+/8 systems.
* **How Bare-Metal Rust Boots:**
  * Like OpenBoot, IBM Open Firmware loads a standard **ELF64 PowerPC binary** via `boot net` (TFTP) or SAS/SCSI disk, passing the Open Firmware client interface pointer in `r5`.
  * Exposes the full hardware device tree (`FDT`), physical memory map, and RTAS hypervisor/firmware calls (`nvram-fetch`, `nvram-store`, `set-indicator` for front-panel operator LCD/LEDs!).
* **Signature Projects:**
  * **Operator Panel LED/LCD Art (`fb-ui`):** Drive the physical front-panel alphanumeric LCD and amber attention LEDs via RTAS `set-indicator` calls.
  * **`8-4-efivar-git-log` / `7-4-acpi-xray-efi` (Device Tree Edition):** Render an interactive visual map of the Open Firmware device tree and memory nodes.

---

## 3. Sun Ray Thin Clients (`Sun Ray 1 / 2 / 3`)

* **Architecture:** Minimal embedded boot ROM (SPARC/MIPS depending on model) with **no local OS**—designed strictly as a dumb network framebuffer terminal.
* **Wire Protocol (`NewT` / Sun Ray OSD Protocol):**
  * On power-up, a Sun Ray broadcasts **DHCP** (requesting vendor-encapsulated options `NewTAuthSrvr` / `AltAuth` / `Firmware`), then opens a **UDP/TCP session** to the server.
  * The display protocol is extraordinarily simple: raw **rectangular bitmap blits (`SetRect` / `FillRect` / `CopyRect`)**, cursor updates, and incoming keyboard/mouse HID packets over UDP.
* **Signature Crossover — UEFI-to-Sun-Ray Network Framebuffer (`8-1-efi-vnc-parasite` / `5-1-efi-ether-forge`):**
  * Instead of implementing RFB/VNC compression, build a lightweight **Sun Ray `NewT` UDP blitter** inside `efi-shell` on an **HP Z640**!
  * Any UEFI app using `fb-ui`'s dirty-tile tracker (`32×32` tiles) can stream raw `BGRX` dirty rectangles over Ethernet straight onto a physical **Sun Ray thin client's monitor**—and read clicks/keys back from the Sun Ray's USB ports—while the Z640 sits inside UEFI firmware.

---

## 4. Shared `fb-ui` Portability Checklist Across All Targets

To keep `fb-ui` drop-in portable across UEFI (`aarch64`, `x86_64`, `armv7`), U-Boot (`mips`), OpenBoot (`sparc64`), and Open Firmware (`powerpc64`):

1. **Pixel Format Abstraction:** Keep `Pixel` parameterized or provide a zero-cost `to_rgbx()` / `to_bgrx()` / `to_rgb565()` row encoder in the platform adapter (MIPS/SPARC/POWER framebuffers are often big-endian `XRGB8888` rather than little-endian `BGRX`).
2. **Endian-Explicit Wire Codecs:** Always use `.to_be_bytes()` / `.from_be_bytes()` (never `as` pointer casts) for network protocols (`NewT`, SLIP, UDP) and firmware tables so big-endian `mips`/`sparc64`/`powerpc64` targets work identically to little-endian `x86_64`/`aarch64`.
3. **Zero `usize` in Cross-Target Structs:** Use explicit `u32` or `u64` in serialized save/wire headers so 32-bit (`armv7`, `mips`) and 64-bit (`x86_64`, `aarch64`, `sparc64`, `powerpc64`) builds stay binary-compatible.
