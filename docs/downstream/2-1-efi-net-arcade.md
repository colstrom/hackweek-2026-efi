# efi-net-arcade

A bare-metal (`#![no_std]`, `#![no_main]`) multiplayer light-cycle arena and ANSI-art micro-BBS written in Rust that uses **UEFI's built-in TCP4/HTTP network stack** (`EFI_TCP4_PROTOCOL` / `EFI_HTTP_PROTOCOL`) to connect two QEMU instances—or fetch live ASCII weather—before an OS ever boots.

## Concept

Firmware networking exists so corporate servers can PXE-boot deployment images. Instead, `efi-net-arcade` claims UEFI's `Tcp4ServiceBinding` protocol over VirtIO-Net (`virtio-net-pci`), negotiates DHCP via `EFI_DHCP4_PROTOCOL`, and opens raw TCP sockets in firmware. You can either link two QEMU VMs over a local Unix socket (`-netdev socket`) for 60 FPS two-player Tron light-cycles, or connect to a host relay to browse a pre-boot ANSI art gallery.

## Key Features

- **Bare-Metal UEFI TCP/IP Client & Listener:** Uses `EFI_TCP4_SERVICE_BINDING_PROTOCOL` and non-blocking `BootServices` completion tokens (`CreateEvent`) to send and receive compact 16-byte binary game state packets without blocking the render loop.
- **2-Player Light-Cycles (`[1] ARENA`):** Classic grid-based Tron arena rendered on GOP with glowing trails, boost meters, and deterministic lockstep input synchronization between two QEMU peers.
- **Pre-Boot HTTP/ANSI Viewer (`[2] BBS`):** Uses `EFI_HTTP_PROTOCOL` (or raw TCP4) to fetch plain-text/CP437 ANSI art pages from a local host server and renders them with a custom 16-color VGA text-mode blitter.
- **NVRAM Callsign & Server Bookmarks:** Persists your 8-character pilot handle and favorite `ip:port` endpoints in UEFI NVRAM runtime variables.

## Design & Architecture Notes

- **Asynchronous Token Polling in UEFI:** `EFI_TCP4_PROTOCOL` operations (`Connect`, `Transmit`, `Receive`) are strictly asynchronous via `EFI_TCP4_COMPLETION_TOKEN` events. Wrap tokens in pinned state machines (`Pin<Box<...>>`) and poll `BootServices::check_event` once per frame—mirroring the zero-stall pattern used for `UsbIo`.
- **QEMU Virtual Networking:** Pair `-device virtio-net-pci,netdev=n0 -netdev socket,id=n0,listen=:1234` on VM 1 with `connect=127.0.0.1:1234` on VM 2 for zero-config peer-to-peer testing on macOS.
- **Core vs. Network Boundary:** Keep `lib.rs` completely unaware of sockets—feed incoming `[u8; 16]` peer frames into `ArenaSession::apply_peer_packet` and emit outbound `[u8; 16]` frames from `tick()`.

## Acceptance Criteria

- [ ] Acquires an IPv4 lease via `EFI_DHCP4_PROTOCOL` (or static fallback) on `virtio-net-pci` inside QEMU.
- [ ] Two QEMU instances connected via `-netdev socket` discover each other and play a responsive 2-player Tron match at 60 FPS.
- [ ] HTTP/TCP mode successfully fetches and renders an ANSI art payload from a local host endpoint onto the GOP framebuffer.
- [ ] Disconnecting a peer cleanly transitions the match to `"LINK LOST"` without hanging UEFI event queues.
- [ ] Core arena physics and packet serialization pass host unit tests (`cargo test --lib`) with zero `unsafe` code.

