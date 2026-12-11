# efi-ether-forge

A bare-metal (`#![no_std]`, `#![no_main]`) Layer-2 raw Ethernet frame visualizer, packet-crafting synth, and bare-metal network sniffer written in Rust that binds directly to **`EFI_MANAGED_NETWORK_PROTOCOL` (`MNP`) / `EFI_SIMPLE_NETWORK_PROTOCOL` (`SNP`)** to see and forge raw MAC frames before an IP stack even exists.

## Concept

Below IPv4, DHCP, and TCP sits raw Layer-2 Ethernet (`EtherType`, MAC addresses, ARP broadcasts, LLDP beacons, and raw 1514-byte frames). `efi-ether-forge` claims `ManagedNetworkServiceBinding` on QEMU's `virtio-net-pci` adapter in promiscuous mode, turning every incoming Ethernet frame on the virtual wire into cascading Matrix-style hex rain and musical synth plucks—while letting you visually assemble and blast custom raw Layer-2 frames (`ARP`, `Wake-on-LAN`, custom `EtherType 0x88B5`) directly onto the wire from GOP.

## Key Features

- **Promiscuous Layer-2 Frame Sniffer:** Uses `EFI_MANAGED_NETWORK_PROTOCOL` (`Configure` with `EnablePromiscuousReceive = true`) and non-blocking `Receive` completion tokens to capture raw Ethernet headers and payloads without stalling the 60 FPS loop.
- **Visual Packet Waterfall & Protocol Decoder (`lib.rs`):** Zero-allocation parser for Ethernet II, ARP, IPv4/IPv6 headers, UDP, and ICMP—rendering color-coded frame blocks on GOP with clickable hex/ASCII inspection via `usb-tablet`.
- **Interactive Frame Forge (`[F]`):** Craft custom 64-to-512 byte Ethernet frames (set destination MAC, `EtherType`, and payload bytes) and transmit them onto the virtual network (`Mnp::transmit`), pinging another QEMU VM or host tap interface at Layer 2.
- **Traffic Sonification / Visual Rhythm:** Maps frame sizes and `EtherType` tags to harmonic bars and pulse ripples across the screen.

## Design & Architecture Notes

- **Why `MNP` over `SNP`:** `SimpleNetworkProtocol` (`SNP`) is single-consumer; if UEFI's built-in PXE/IP stack already opened `SNP` exclusively, `open_protocol_exclusive` can conflict. `EFI_MANAGED_NETWORK_PROTOCOL` (`MNP`) sits right on top of `SNP` as UEFI's native multi-consumer Layer-2 multiplexer.
- **QEMU Multi-Node Wire:** Connect two VMs via `-netdev socket` (or a host bridge) so frames forged in VM 1 appear instantaneously in VM 2's waterfall visualizer.
- **Zero-Allocation Frame Ring Buffer:** Store the last 64 captured frames in a fixed `[CapturedFrame; 64]` ring buffer (`128`-byte preview + full metadata) inside `lib.rs`.

## Acceptance Criteria

- [ ] Claims an `EFI_MANAGED_NETWORK_PROTOCOL` child handle on `virtio-net-pci` and receives raw Layer-2 frames asynchronously.
- [ ] Renders a live, scrolling visual waterfall of captured Ethernet frames with color-coded `EtherType` tags (`ARP`, `IPv4`, `IPv6`, `Custom`).
- [ ] Clicking any captured frame with `usb-tablet` opens a full hex/ASCII header breakdown modal.
- [ ] Forging and transmitting a custom Layer-2 frame (`EtherType 0x88B5`) from one QEMU VM is captured and decoded live by a second QEMU VM on the same socket.
- [ ] Ethernet/ARP/IP header parsers and ring-buffer state pass `cargo test --lib` with zero `unsafe` blocks.
