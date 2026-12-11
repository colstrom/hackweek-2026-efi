# efi-pxe-cast

A bare-metal (`#![no_std]`, `#![no_main]`) **multicast TFTP / MTFTP pixel-art cinema & communal canvas** written in Rust powered by **UEFI's legacy netboot workhorse `EFI_PXE_BASE_CODE_PROTOCOL`**—turning firmware's built-in DHCP/TFTP/MTFTP PXE engine into a live streaming video receiver and collaborative multi-VM pixel wall before an OS loads.

## Concept & Vibes

Every network-capable UEFI firmware ships with `EFI_PXE_BASE_CODE_PROTOCOL` (`UefiPxeBcDxe`), containing a complete built-in DHCP client, UDP packet transceiver (`UdpRead` / `UdpWrite`), TFTP file downloader (`Mtftp`), and ARP cache—all implemented inside firmware DXE drivers so you don't even have to touch `Tcp4` or `Udp4` service bindings! `efi-pxe-cast` hijacks `PxeBaseCode` to stream compressed RLE pixel-art animations over TFTP/MTFTP from a host Python/Rust server (or multicast PXE broadcast) straight onto the GOP framebuffer at 30–60 FPS.

### Design Rules & Anti-Goals
- **Zero network-stack boilerplate:** Let `EFI_PXE_BASE_CODE_PROTOCOL` handle ARP resolution, IPv4 routing, and TFTP block retransmission natively.
- **Anti-goals:** Not a PXE OS-kernel loader; stream compact custom `.pxef` animation frames and interactive pixel-wall deltas (`<= 64 KB`).

## Key Features

- **PXE `Mtftp` Live Frame Streamer:** Fetches sequential or multicast TFTP frame chunks directly into a bounded `lib.rs` RLE decoder buffer and blits them onto GOP.
- **ARP Cache & PXE Packet Inspector (`[A]`):** Reads firmware's live internal `PxeBaseCode::mode().arp_cache` and `dhcp_ack` packets, rendering discovered MAC-to-IP neighbors as glowing nodes on the HUD.
- **Interactive Pixel-Wall Stamp (`usb-tablet`):** Click anywhere on the GOP canvas to fire a `PxeBaseCode::udp_write` coordinate packet back to the host relay, painting pixels visible to every other booting QEMU VM!

## Design & Architecture Notes

- **QEMU Hardware & Flags:** QEMU's built-in SLIRP user-mode network (`-netdev user,id=u0,tftp=target/dist/tftp`) literally includes a **built-in TFTP server** out of the box—zero external daemon required to test TFTP streaming on macOS!
- **Upstream Shell Pressure-Test (`fb-ui`):** Exercises RLE sprite/frame decompression into `Canvas<'a>`.
