# efi-numbers-station

A bare-metal (`#![no_std]`, `#![no_main]`) distributed swarm visualizer and covert DNS-tunnel radio written in Rust that uses **UEFI's native `EFI_UDP4_PROTOCOL` and `EFI_DNS4_PROTOCOL`** to synchronize glowing firefly swarms across multiple QEMU VMs over LAN multicast—or receive pixel-art broadcasts encoded inside DNS queries before an OS boots.

## Concept & Vibes

Enterprise firmware includes full UDP and DNS resolvers so datacenters can look up netboot servers by hostname. `efi-numbers-station` repurposes that stack into an ambient, ghost-in-the-machine radio receiver: boot two or more QEMU instances on a virtual LAN and their on-screen fireflies organically synchronize their flashing phases via UDP multicast heartbeats (Kuramoto coupled oscillators over bare-metal sockets), or tune the virtual dial to a host "Numbers Station" that streams compressed 16x16 pixel-art icons and chiptune melodies encoded inside hex-labeled DNS `A`/`TXT` lookups.

### Design Rules & Anti-Goals
- **Ambient & tactile:** Feels like tuning a shortwave radio dial in the dark before your computer wakes up.
- **Anti-goals:** Not a general web browser or full RFC-compliant recursive DNS server; keep wire packets tiny (`<= 256` bytes) and stateless.

## Key Features

- **Kuramoto Firefly Swarm Sync (`EFI_UDP4_PROTOCOL`):** Each booting VM renders a swarm of drifting bioluminescent particles on GOP and broadcasts lightweight UDP phase beacons (`GroupJoin` multicast), visually locking phases together when multiple VMs run side-by-side.
- **DNS-Tunnel Postcard Receiver (`EFI_DNS4_PROTOCOL`):** Encodes station frequency and frame requests into synthetic domain queries (`f042.seq07.station.local`) and decodes incoming IPv4 `A` records (4 bytes of pixel/note data per IP!) into live pixel-art transmissions on screen.
- **Interactive Shortwave Tuning Dial (`usb-tablet` + Keyboard):** Drag a glowing analog frequency slider across the GOP screen to sweep between channels, watch signal-strength bars fluctuate, and capture incoming transmissions into an NVRAM "Logbook."

## Design & Architecture Notes

- **QEMU Hardware & Flags:** Use `-device virtio-net-pci,netdev=lan0 -netdev socket,id=lan0,mcast=230.0.0.1:1234` in `justfile` so multiple QEMU instances (and an optional tiny host Python/Rust radio transmitter) share a zero-config multicast ether on macOS.
- **Firmware Traps & Edge Cases:**
  - `EFI_UDP4_PROTOCOL` and `EFI_DNS4_PROTOCOL` use asynchronous `CompletionToken` events (`CreateEvent` + `CheckEvent`). Never block inside `WaitForEvent`; poll tokens non-blockingly once per `FrameClock` tick.
  - Provide an offline "Static / Simulated Broadcast" mode if no network adapter is attached so the UI remains interactive standalone.
- **Upstream Shell Pressure-Test (`fb-ui` / `efi-shell`):** Exercises `fb-ui` slider/dial hit-testing, `StackBuf` hex/IP formatting, and `efi-shell` async event polling.

## Acceptance Criteria

- [ ] Initializes `EFI_UDP4_PROTOCOL` on `virtio-net-pci` and joins a multicast group without blocking the 60 FPS GOP render loop.
- [ ] Booting two QEMU VMs on the same `-netdev socket,mcast=...` bus visibly synchronizes their firefly pulse rhythms within 10 seconds.
- [ ] Tuning to a host DNS responder decodes incoming `A`/`TXT` record payloads into live pixel-art frames on GOP.
- [ ] Captured broadcasts persist to UEFI NVRAM and survive VM restarts.
- [ ] Coupled-oscillator math, DNS-record pixel decoders, and dial geometry pass `cargo test --lib` with `#![deny(unsafe_code)]`.
