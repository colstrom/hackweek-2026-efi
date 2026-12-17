# Downstream UEFI Catalog Index (36 Projects — Grouped & Effort-Sorted)

> *Functional index of `docs/downstream/*` sorted from lowest to highest estimated implementation effort within each domain.*
>
> * **Numbering convention:** `0-*` blueprints (`0-0`..`0-3`) started from a concrete project idea and mapped it onto UEFI; `1-*` through `9-*` started from an obscure UEFI protocol or hardware quirk and designed a toy around it. Both serve the same goal: generating real downstream usage to pressure-test `fb-ui` and `efi-shell` before extracting them.*

---

## Effort Tier Legend
* **S (Small — 1–2 sessions):** Uses existing `hackweek-2026-efi` GOP, `FrameClock`, `UsbTablet`, and `Nvram` primitives with straightforward synchronous UEFI calls.
* **M (Medium — 3–5 sessions):** Adds `SimpleFileSystem`, aligned `BlockIo`/table parsers, or single-protocol non-blocking state machines.
* **L (Large — 1–2 weeks):** Requires multi-step async completion token loops, custom VirtIO/PCI DMA rings, or substantial standalone simulation/CPU engines.
* **XL (Extra Large — Multi-week / Flagship):** Combines deep stateful core engines, multi-protocol orchestration, or custom hardware exception/MMU trampolines.

---

## 1. Framebuffer Toys, Pre-Boot Games & NVRAM Orchestration
*Focus: Pure GOP software rendering, cycle-counter timing, `SimpleFileSystem`, and `RuntimeServices` NVRAM / Capsule / Boot-Manager state.*

| Effort | Project | File | Primary UEFI Primitives | Core Hook |
| :--- | :--- | :--- | :--- | :--- |
| **S** | **boot-ware-efi** | `1-2-boot-ware-efi.md` | `GOP`, `FrameClock`, `UsbTablet`, `NVRAM` | *WarioWare*-style 5-second micro-game gauntlet gating OS boot |
| **S** | **nvram-pet-efi** | `1-1-nvram-pet-efi.md` | `RuntimeServices::get_time` (RTC), `NVRAM`, `GOP` | Tamagotchi living in SPI flash that ages across cold boots via RTC deltas |
| **M** | **melt-efi** | `1-4-melt-efi.md` | `GOP` (`BltOp::VideoToBuffer`), `LoadImage`/`StartImage` | Captures the live boot screen and dissolves it with DOOM melt / physics before chain-booting |
| **M** | **bios-zork-efi** | `2-3-bios-zork-efi.md` | `GOP` / `SimpleTextOutput`, `NVRAM`, `ResetType::WARM` | Psychological horror text adventure disguised as a 1998–2008 AMI/Award BIOS Setup utility |
| **M** | **tty-wolf-efi** | `3-4-tty-wolf-efi.md` | `EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL` (`'▀'`/`'▄'` half-blocks) | 60 FPS Wolfenstein raycaster & falling-sand sandbox over text-mode / headless serial |
| **M** | **efi-boot-roulette** | `9-6-efi-boot-roulette.md` | `EFI_LOAD_OPTION`, `DevicePath`, `BootNext`, `ResetType::WARM` | Spinning prize wheel that encodes binary `BootXXXX` entries and launches random `/EFI/TOYS/*.EFI` via `BootNext` |
| **L** | **capsule-loop-efi** | `4-4-capsule-loop-efi.md` | `RuntimeServices::update_capsule` (`PERSIST_ACROSS_RESET`) | *Outer Wilds* 60-second time-loop puzzle preserving 1 MB of DRAM replay ghosts across warm reboots |

---

## 2. Firmware Tables, Memory Maps, Bus Introspection & Telemetry
*Focus: Read-only discovery and visualization of ACPI namespaces/FPDT, SMBus/PCI registers, EDID, memory descriptors, and raw disks.*

| Effort | Project | File | Primary UEFI Primitives | Core Hook |
| :--- | :--- | :--- | :--- | :--- |
| **S** | **silicon-totem-efi** | `2-4-silicon-totem-efi.md` | `EFI_EDID_ACTIVE_PROTOCOL`, `SMBIOS` | Hashes monitor chromaticity/serial + SMBIOS bytes into a deterministic geometric organism |
| **M** | **efivar-git-log** | `8-4-efivar-git-log.md` | `GetNextVariableName`, `GetMemoryMap` | Zoomable physical RAM treemap & cross-boot NVRAM mutation diff museum |
| **M** | **root-bridge-scope** | `7-6-root-bridge-scope.md` | `EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL` (`Mem.Read`/`Io.Read`) | 16-channel live MMIO logic analyzer snooping xHCI `MFINDEX` and hardware counters at 60 FPS |
| **M** | **efi-bus-poker** | `5-4-efi-bus-poker.md` | `EFI_SMBUS_HC_PROTOCOL`, `set_watchdog_timer`, `PciRootBridgeIo` | I2C/SMBus address scanner + "Dead Man's Switch" hardware watchdog defusal game |
| **M** | **sector-crawler-efi** | `3-1-sector-crawler-efi.md` | `EFI_BLOCK_IO_PROTOCOL`, `EFI_DEVICE_PATH_PROTOCOL` | Turns raw disk LBA entropy & magic headers into a playable dungeon / sector hex explorer |
| **M** | **efi-disk-carver** | `9-2-efi-disk-carver.md` | `EFI_DISK_IO_PROTOCOL` / `EFI_DISK_IO2_PROTOCOL` | Unaligned byte-stream forensic scanner carving deleted PNG/ZIP clues from raw partition gaps |
| **M** | **silicon-terrarium-efi** | `3-2-silicon-terrarium-efi.md` | `ACPI` (`XSDT`/`MADT`), `EFI_PCI_IO_PROTOCOL` | Populates a pixel-art aquarium with creatures mapped to live PCI devices & CPU cores |
| **M** | **efi-fpdt-archaeologist** | `9-4-efi-fpdt-archaeologist.md` | `ACPI FPDT`, `EFI_TIMESTAMP_PROTOCOL` | Interactive Chrome-tracing flamegraph of EDK2's own pre-boot SEC/PEI/DXE execution timeline |
| **L** | **debug-efi** | `0-3-debug-efi.md` | `GOP`, `SerialIo`, `DebugSupport`, `GetMemoryMap`, `PciRootBridgeIo` | Interactive MS-DOS `DEBUG.COM` monitor, live disassembler, clickable memory map & scratchpad stepper |
| **L** | **acpi-xray-efi** | `7-4-acpi-xray-efi.md` | `EFI_ACPI_SDT_PROTOCOL` (`GetChild` / `GetOption`) | Interactive `\_SB` ACPI namespace tree walker and raw AML bytecode / `_HID` inspector |

---

## 3. Storage, Pass-Through Controllers, Self-Inspection & Protocol Providers
*Focus: Raw SCSI/NVMe command submission, PE32+ binary self-inspection/mutation, RAM disks, and publishing resident firmware protocols.*

| Effort | Project | File | Primary UEFI Primitives | Core Hook |
| :--- | :--- | :--- | :--- | :--- |
| **S** | **efi-pe-quine-theater** | `8-7-efi-pe-quine-theater.md` | `EFI_LOADED_IMAGE_PROTOCOL` (`ImageBase` / `ImageSize`) | Live self-disassembler & opcode-entropy spectrogram of the binary's own `.text`/`.rodata` in RAM |
| **M** | **efi-mitosis** | `4-1-efi-mitosis.md` | `EFI_LOADED_IMAGE_PROTOCOL`, `SimpleFileSystem`, `LoadImage` | Self-inspecting PE32+ organism that mutates its `.dna` section on disk and chain-boots descendants |
| **M** | **efi-ramdisk-tarot** | `8-3-efi-ramdisk-tarot.md` | `EFI_RAM_DISK_PROTOCOL`, `EFI_RNG_PROTOCOL` | Deals procedural pixel-art tarot spreads and materializes a hot-mounted `fsX:` RAM disk with `.nsh` prophecies |
| **L** | **nvme-polygraph-efi** | `7-3-nvme-polygraph-efi.md` | `EFI_NVM_EXPRESS_PASS_THRU_PROTOCOL` | Fires raw NVMe SQEs (`Identify`, `SMART`, `Read`) and plots cycle-accurate latency polygraphs |
| **L** | **efi-tape-deck** | `6-4-efi-tape-deck.md` | `EFI_EXT_SCSI_PASS_THRU_PROTOCOL` (`virtio-scsi-pci`) | Motorized reel-to-reel tape transport recording/playing raw blocks via SCSI `READ(10)`/`WRITE(10)` CDBs |
| **L** | **ghost-drive-efi** | `5-2-ghost-drive-efi.md` | `InstallMultipleProtocolInterfaces` (`BlockIo` + `DevicePath`) | Publishes a synthetic RAM-backed FAT16 volume into Boot Services visible as `fsX:` in UEFI Shell |
| **L** | **shell-rpg-efi** | `6-6-shell-rpg-efi.md` | `EFI_SHELL_DYNAMIC_COMMAND_PROTOCOL`, `SetEnv`, `GOP` | Registers resident RPG verbs (`look`, `cast`, `scry`) directly into the `Shell>` command line |
| **L** | **efi-driver-hijack** | `9-5-efi-driver-hijack.md` | `EFI_DRIVER_BINDING_PROTOCOL`, `DisconnectController` | Interactive handle-database graph visualizer & hot-plug driver interceptor for live QEMU devices |

## 4. Networking, Serial IP & Distributed Multi-VM Protocols
*Focus: Non-blocking `CompletionToken` state machines across UART SLIP, Layer-2 Ethernet, PXE/TFTP, UDP multicast, TCP, DNS, HTTP, VNC, and TLS.*

| Effort | Project | File | Primary UEFI Primitives | Core Hook |
| :--- | :--- | :--- | :--- | :--- |
| **M** | **efi-ether-forge** | `5-1-efi-ether-forge.md` | `EFI_MANAGED_NETWORK_PROTOCOL` (`MNP`, promiscuous) | Layer-2 raw Ethernet packet waterfall sniffer and custom MAC frame blaster |
| **M** | **efi-pxe-cast** | `9-3-efi-pxe-cast.md` | `EFI_PXE_BASE_CODE_PROTOCOL` (`Mtftp`, `UdpWrite`, `Arp`) | Streams RLE pixel-art animations via PXE TFTP/MTFTP and paints a communal multi-VM pixel wall |
| **L** | **efi-serial-ppp-doom** | `8-5-efi-serial-ppp-doom.md` | `EFI_SERIAL_IO_PROTOCOL` (RFC 1055 SLIP + IPv4/ICMP/UDP) | Zero-NIC IPv4 stack over raw UART—answer real `ping` packets from macOS inside UEFI |
| **L** | **efi-numbers-station** | `6-2-efi-numbers-station.md` | `EFI_UDP4_PROTOCOL` (multicast), `EFI_DNS4_PROTOCOL` | Kuramoto firefly swarm sync across QEMU VMs + pixel-art radio decoded from DNS `A` records |
| **L** | **efi-net-arcade** | `2-1-efi-net-arcade.md` | `EFI_TCP4_PROTOCOL`, `EFI_DHCP4_PROTOCOL`, `EFI_HTTP_PROTOCOL` | 2-player lockstep Tron light-cycles over QEMU `-netdev socket` + ANSI BBS viewer |
| **L** | **efi-redfish-pong** | `7-1-efi-redfish-pong.md` | `EFI_HTTP_PROTOCOL`, `EFI_REST_JSON_STRUCTURE_PROTOCOL` | REST arcade client hydrating `#[repr(C)]` structs via firmware's native JSON DXE driver |
| **L** | **efi-vnc-parasite** | `8-1-efi-vnc-parasite.md` | `GOP->Blt` hook, `EFI_TCP4_PROTOCOL` (RFB 3.3 server) | Resident VNC server streaming dirty GOP tiles and injecting remote mouse/keys into any UEFI screen |
| **XL** | **efi-tls-orrery** | `6-5-efi-tls-orrery.md` | `EFI_TLS_PROTOCOL`, `EFI_TLS_CONFIGURATION_PROTOCOL`, `TCP4` | Turns live TLS 1.2/1.3 handshakes and X.509 certificates into an interactive planetary orrery |

---

## 5. Cryptography, Security & Firmware HII / Localization
*Focus: Hardware entropy, PKCS#7 signature verification, smart card APDUs, TPM 2.0 PCRs, Unicode collation, and runtime HII font injection.*

| Effort | Project | File | Primary UEFI Primitives | Core Hook |
| :--- | :--- | :--- | :--- | :--- |
| **S** | **nvram-vault-efi** | `1-5-nvram-vault-efi.md` | `NVRAM` (`NON_VOLATILE`), `zeroize`, `chacha20poly1305` | Camouflaged pre-boot secret notepad scattered across fake hardware-calibration NVRAM blobs |
| **S** | **efi-unicode-collator** | `8-6-efi-unicode-collator.md` | `EFI_UNICODE_COLLATION_PROTOCOL` (`StrToFat`, `MetaiMatch`) | Interactive 8.3 FAT filename mangler lab & wildcard glob golf powered by firmware's collation DXE |
| **M** | **efi-lava-lamp** | `4-3-efi-lava-lamp.md` | `EFI_RNG_PROTOCOL` (`virtio-rng-pci`), `EFI_HASH2_PROTOCOL` | Hardware-entropy plasma lamp that mines rare leading-zero SHA-256 "lucky frames" |
| **M** | **seal-of-quality-efi** | `7-5-seal-of-quality-efi.md` | `EFI_PKCS7_VERIFY_PROTOCOL`, `SimpleFileSystem` | Verifies `.cart` signatures—rewarding valid carts with a gold seal and tampered ones with Glitch Mode |
| **L** | **glyph-virus-efi** | `5-3-glyph-virus-efi.md` | `EFI_HII_DATABASE_PROTOCOL`, `EFI_HII_FONT_PROTOCOL` | Interactive `8x19` pixel font editor that hot-patches firmware's global console font at runtime |
| **L** | **efi-launch-key** | `7-2-efi-launch-key.md` | `EFI_SMART_CARD_READER_PROTOCOL` (`usb-ccid`) | Cold War launch console requiring physical smart card insertion + ISO-7816 PIN/EEPROM APDUs |
| **L** | **tpm-hellraiser-efi** | `4-2-tpm-hellraiser-efi.md` | `EFI_TCG2_PROTOCOL` (`swtpm`), `NVRAM` | *Hellraiser*-style puzzle box binding face rotations to `TPM2_PCR_Extend` & `TPM2_Unseal` |

---

## 6. Audio, Emulation, CPU Traps & Simulation Engines
*Focus: Custom PCI VirtIO drivers, SMP multiprocessing, native CPU exception/MMU hooks, and full simulation engines.*

| Effort | Project | File | Primary UEFI Primitives | Core Hook |
| :--- | :--- | :--- | :--- | :--- |
| **S** | **efi-uart-synth** | `2-2-efi-uart-synth.md` | `EFI_SERIAL_IO_PROTOCOL` (non-blocking UART) | Bidirectional `31,250`-baud MIDI controller & XY-pad bridged to macOS CoreMIDI |
| **M** | **efi-regex-golf** | `6-3-efi-regex-golf.md` | `EFI_REGULAR_EXPRESSION_PROTOCOL` | Regex Golf puzzle terminal & L-system plant generator powered by firmware's native regex DXE |
| **M** | **acpi-theremin-efi** | `8-2-acpi-theremin-efi.md` | `EFI_SIMPLE_TEXT_INPUT_EX_PROTOCOL`, `BootServices::set_timer` | Dual-antenna continuous theremin with key-up/down chords & physical keyboard LED light organ |
| **L** | **efi-march-rs** | `1-3-efi-march-rs.md` | `EFI_MP_SERVICES_PROTOCOL` (`StartupAllAPs`) | Multi-core bare-metal 3D SDF raymarcher distributing screen tiles across all vCPUs |
| **L** | **sg1000-efi** | `0-1-sg1000-efi.md` | `SimpleFileSystem`, `UsbIo` boot-kbd, `FrameClock` (`16,688 µs`) | Cycle-accurate Sega SG-1000 (`z80emu` + TMS9918A VDP) console emulator in UEFI |
| **L** | **efi-tracker-rs** | `1-6-efi-tracker-rs.md` | `EFI_PCI_IO_PROTOCOL` (`virtio-sound-pci`, DMA Virtqueues) | Bare-metal `virtio-sound` PCI driver + 4-channel chiptune step-sequencer & oscilloscope |
| **L** | **efi-virtgpu-blitter** | `9-1-efi-virtgpu-blitter.md` | `EFI_PCI_IO_PROTOCOL` (`virtio-gpu-pci` Virtqueues) | Bypasses `GOP->Blt` with raw `controlq`/`cursorq` DMA 2D resources & hardware cursor planes |
| **L** | **fault-synth-efi** | `3-3-fault-synth-efi.md` | `EFI_DEBUG_SUPPORT_PROTOCOL` / `EFI_CPU_ARCH_PROTOCOL` | Live machine-code hex sequencer catching `#DE`/`#UD`/`BRK` CPU traps as generative art |
| **XL** | **efi-gameshark** | `0-0-efi-gameshark.md` | `EFI_PCI_IO_PROTOCOL` (`ivshmem-plain` BAR 2), `NVRAM` | Two-VM bare-metal memory scanner, live RAM activity heatmap, cheat freezer & JTAG RPC probe |
| **XL** | **mmu-pinball-efi** | `6-1-mmu-pinball-efi.md` | `EFI_MEMORY_ATTRIBUTE_PROTOCOL`, `DebugSupport` page faults | Pinball table where bumpers/flippers are live `EFI_MEMORY_RP` pages triggering real MMU faults |
| **XL** | **backplane-efi** | `0-2-backplane-efi.md` | `SimpleFileSystem` (`postcard`), `GOP`, `UsbTablet` | 4-state + hybrid RC/nodal digital/analog breadboard workbench with `z80emu`, `mos6502` & `rhai` |
