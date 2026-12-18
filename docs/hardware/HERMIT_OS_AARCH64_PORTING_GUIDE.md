# `aarch64-unknown-hermit` (HermitOS Unikernel) Porting Guide

> *Companion architecture note for running `fb-ui` and the `#![no_std]` simulation cores (`sg1000-core`, `backplane-efi/sim-core`, `efi-march-rs`, `tty-wolf`) as standalone bare-metal Rust unikernels on **HermitOS** (`aarch64-unknown-hermit`).*

---

## 1. Architectural Shift (`efi-shell` vs. `hermit-shell`)

HermitOS is a single-address-space Rust unikernel that boots via the **Linux ARM64 Image boot protocol / Device Tree (`FDT`)** (under QEMU `-M virt -accel hvf`, `uhyve`, or U-Boot `booti`), rather than UEFI Boot/Runtime Services.

* **`fb-ui` & `*-core` Crates (Zero Changes):** Because `#![no_std]` crates compile natively inside `std` targets, `fb-ui`, `sg1000-core`, and `backplane-efi/sim-core` drop straight into `aarch64-unknown-hermit` untouched.
* **`hermit-shell` Replaces `efi-shell`:** Instead of raw UEFI protocol FFI and pinned async tokens, HermitOS exposes standard Rust `std` (`std::thread`, `std::net` over `smoltcp`, `std::fs` over `virtio-fs`/`uhyve`, `std::time::Instant`) compiled directly into the bare-metal unikernel ELF.

| Subsystem | UEFI (`efi-shell`) | HermitOS (`hermit-shell`) |
| :--- | :--- | :--- |
| **UI & Sim Cores** | `#![no_std]` `fb-ui` + `*-core` | **Identical crates** (zero changes) |
| **Multithreading** | `EFI_MP_SERVICES_PROTOCOL` (`StartupAllAPs`) | Standard **`std::thread::spawn`** across `-smp` cores |
| **Networking** | Non-blocking `EFI_TCP4` / `UDP4` completion tokens | Standard **`std::net`** (`smoltcp` inside the unikernel) |
| **Persistence** | `SimpleFileSystem` + `NVRAM` variables | Standard **`std::fs`** (`virtio-fs` or `uhyve` host proxy) |
| **Time & Pacing** | `CNTVCT_EL0` / `RDTSC` + `boot::stall` | Standard **`std::time::Instant`** / `thread::sleep` |
| **Display Output** | `EFI_GRAPHICS_OUTPUT_PROTOCOL` (`GOP`) | **Headless VNC server**, **ANSI Truecolor UART**, or **`virtio-gpu`** |

---

## 2. Solving Display Output (No Native GOP)

HermitOS targets cloud/HPC unikernel workloads (PL011 UART serial + `virtio-net` + `virtio-fs`) and does not ship a built-in UEFI GOP framebuffer driver. Three clean `hermit-shell` display backends unlock all graphical apps:

### Option A — Embedded VNC (`RFB 3.3`) Framebuffer Streamer (`8-1-efi-vnc-parasite`)
* Render `fb-ui`'s `BGRX` `Canvas` into an in-memory `Vec<Pixel>` buffer.
* Spawn a background `std::thread` running a lightweight `std::net::TcpListener` (`0.0.0.0:5900`) implementing raw `BGRX` RFB 3.3 dirty-tile updates (`32×32` tiles) and forwarding VNC mouse/key events into `fb-ui::PointerEvent`.
* Forward port `5901 -> 5900` in QEMU (`-netdev user,id=u0,hostfwd=tcp::5901-:5900`) and connect with **macOS Screen Sharing (`vnc://127.0.0.1:5901`)** to run `backplane-efi`, `sg1000-efi`, or `boot-ware-efi` with full pointer/keyboard input.

### Option B — 24-Bit ANSI Truecolor Half-Blocks (`3-4-tty-wolf-efi`)
* Downsample `fb-ui`'s `Canvas` into `'▀'` (`U+2580`) / `'▄'` (`U+2584`) character cells over Hermit's PL011 UART (`println!`) using 24-bit ANSI escape codes (`\x1b[38;2;R;G;Bm` + `\x1b[48;2;R;G;Bm`).
* Runs directly inside **macOS Terminal / iTerm2** over `-nographic` serial stdio with zero network setup.

### Option C — Custom `virtio-gpu-pci` Driver (`9-1-efi-virtgpu-blitter`)
* Port the bare-metal `virtio-gpu` `controlq` / `cursorq` Virtqueue driver into Hermit's PCI layer to drive QEMU's graphical display window directly.

---

## 3. Downstream Catalog Triage for HermitOS

### Tier 1 — Immediate Ports (Cleaner & Faster on HermitOS)
* **`1-3-efi-march-rs` (Multi-Core SDF Raymarcher):** Replace `MpServices` C-ABI callbacks with `std::thread::spawn` workers pulling tile indices from an `AtomicUsize` queue across all `-smp` vCPUs.
* **`0-1-sg1000-efi` & `0-2-backplane-efi`:** Drop `sg1000-core` and `sim-core` in unchanged; back `DocumentStore` with `std::fs` over `virtio-fs` and present frames via VNC or `virtio-gpu`.
* **`2-1-efi-net-arcade` & `6-2-efi-numbers-station`:** Replace pinned `CompletionToken` state machines with standard `std::net::TcpStream` / `UdpSocket` (supporting UDP multicast out of the box).
* **`6-5-efi-tls-orrery`:** Pair `std::net::TcpStream` with `rustls` (or inspect raw TLS handshake bytes) without needing `TlsDxe`.
* **`3-4-tty-wolf-efi` & `8-5-efi-serial-ppp-doom`:** Run `'▀'`/`'▄'` raycasting or SLIP framing directly over Hermit's UART console.
* **`0-0-efi-gameshark` (Cross-Kernel RAM Probe):** Hermit's PCI bus enumerates `ivshmem-plain` (`1AF4:1110`), allowing a Hermit unikernel to scan and freeze live memory inside a second Hermit VM—or even inside a parallel **UEFI VM** sharing the same `/tmp/efi-jtag-bus.bin` backing file!

### Tier 2 — Adaptable with Storage/Host Shims
* **`1-1-nvram-pet-efi`, `1-5-nvram-vault-efi`, `4-3-efi-lava-lamp`:** Replace `RuntimeServices` NVRAM calls with small binary files on `virtio-fs` / `uhyve` (and `getrandom` / `virtio-rng` for entropy).
* **`1-2-boot-ware-efi` & `1-4-melt-efi`:** Work out of the box over the VNC or `virtio-gpu` display backend (capture a synthetic desktop PNG/BMP for `melt-efi` since there is no pre-existing GOP splash screen).

### Tier 3 — Stay on UEFI (`aarch64-unknown-uefi` / `x86_64-unknown-uefi`)
Projects whose core mechanic depends on inspecting or hijacking UEFI DXE protocols have no equivalent in a Linux-booted unikernel:
* **UEFI DXE / HII Protocols:** `2-3-bios-zork-efi` (Stage 1 `FormBrowser2`), `5-3-glyph-virus-efi` (`HiiFont`), `6-6-shell-rpg-efi` (`EFI_SHELL_DYNAMIC_COMMAND_PROTOCOL`), `9-5-efi-driver-hijack` (`DriverBinding`), `7-1-efi-redfish-pong` (`RestJsonStructureDxe`), `8-6-efi-unicode-collator`, `6-3-efi-regex-golf`.
* **UEFI Boot Manager & Firmware Tables:** `9-6-efi-boot-roulette` (`BootNext`), `4-4-capsule-loop-efi` (`UpdateCapsule`), `9-4-efi-fpdt-archaeologist` (`ACPI FPDT`), `5-4-efi-bus-poker` (`SMBus`), `2-4-silicon-totem-efi` (`EDID`).

---

## 4. QEMU `aarch64` Run Recipe (`-M virt -accel hvf`)

```sh
# 1. Build the HermitOS unikernel ELF
cargo build --release --target aarch64-unknown-hermit

# 2. Boot directly under QEMU Apple Silicon HVF with VirtIO-Net (VNC port forward) & VirtIO-RNG
qemu-system-aarch64 \
  -M virt -cpu host -accel hvf -smp 4 -m 512M \
  -kernel target/aarch64-unknown-hermit/release/my-unikernel \
  -nographic \
  -device virtio-net-pci,netdev=u0 \
  -netdev user,id=u0,hostfwd=tcp::5901-:5900 \
  -object rng-random,id=rng0,filename=/dev/urandom \
  -device virtio-rng-pci,rng=rng0
```
