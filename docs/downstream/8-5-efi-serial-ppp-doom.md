# efi-serial-ppp-doom

A bare-metal (`#![no_std]`, `#![no_main]`) **SLIP / PPP IPv4 packet router over raw UART (`EFI_SERIAL_IO_PROTOCOL`)** written in Rust that tunnels real ICMP `ping` and UDP packets between your macOS host and UEFI firmware over a `-serial` pipe—with **zero virtual NIC (`virtio-net-pci`) attached**.

## Concept & Vibes

Normally, networking in UEFI requires a PCI Ethernet card (`virtio-net-pci`). `efi-serial-ppp-doom` strips out the NIC completely and implements **RFC 1055 SLIP (Serial Line IP)** + minimal IPv4 / ICMP Echo / UDP framing in `#![no_std]` Rust on top of `EFI_SERIAL_IO_PROTOCOL`. Pair QEMU's `-serial unix:/tmp/uefi-slip.sock` with a tiny host `tun` / socat bridge on macOS, and you can literally `ping 192.168.7.2` from macOS Terminal and watch real ICMP echo packets bounce off your bare-metal UEFI GOP oscilloscope before an OS exists!

### Design Rules & Anti-Goals
- **Zero-NIC networking:** Proves you can speak standard IPv4/ICMP/UDP over nothing more than a 1980s serial port in firmware.
- **Anti-goals:** Not a full TCP congestion-control stack; stick to stateless SLIP framing (`END 0xC0`, `ESC 0xDB`), IPv4 header checksums, ICMP Echo Reply, and single-port UDP datagrams.

## Key Features

- **Zero-Allocation SLIP + IPv4/ICMP/UDP Engine (`lib.rs`):** Parses incoming SLIP frames from a fixed `[u8; 2048]` ring buffer, validates IPv4 checksums, auto-replies to ICMP `ping` requests, and routes UDP datagrams into an interactive GOP particle/chat canvas.
- **Live Serial Line Oscilloscope (`GOP`):** Visualizes raw TX/RX byte framing (`END`, `ESC`, payload bytes), baud throughput, and round-trip ping bursts at 60 FPS.
- **Interactive UDP Beacon Sender (`usb-tablet` + Keyboard):** Fire custom UDP packets back to the macOS host (`192.168.7.1`) straight from firmware.
