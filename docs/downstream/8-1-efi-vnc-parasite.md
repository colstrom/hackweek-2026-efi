# efi-vnc-parasite

A bare-metal (`#![no_std]`, `#![no_main]`) resident **RFB / VNC remote-desktop server** written in Rust that hooks into **`EFI_GRAPHICS_OUTPUT_PROTOCOL` (`Blt` wrapper) and `EFI_SIMPLE_POINTER_PROTOCOL` / `EFI_SIMPLE_TEXT_INPUT_EX_PROTOCOL`**, turning any UEFI environment—including the UEFI Shell, another bootloader, or your other downstream toys—into a remotely viewable and controllable KVM session over `EFI_TCP4_PROTOCOL` before an OS ever boots.

## Concept & Vibes

Enterprise servers pay thousands of dollars for dedicated BMC / IPMI out-of-band KVM hardware just so admins can see BIOS screens over the network. `efi-vnc-parasite` implements a zero-allocation RFB 3.3/3.8 (VNC) server in `#![no_std]` Rust that hooks `GOP->Blt` in Boot Services, streams dirty framebuffer rectangles over a non-blocking `TCP4` socket, and injects remote VNC mouse clicks and keystrokes straight into firmware input protocols—meaning you can VNC into your UEFI Shell from macOS Screen Sharing while the VM has no OS installed.

### Design Rules & Anti-Goals
- **Zero-dependency RFB:** Implement raw `Raw` + `RRE` / `CopyRect` RFB encodings in `#![no_std]` Rust (`lib.rs`) without `flate2`/`zlib` heap bloat.
- **Anti-goals:** Not a multi-client enterprise VDI server; support 1 active RFB viewer with clean reconnect handling.

## Key Features

- **Resident `GOP->Blt` Shadow Interceptor:** Wraps the active `GraphicsOutput` `Blt` function pointer with an `extern "efiapi"` trampoline that mirrors `BufferToVideo` regions into a shadow `BGRX` diff buffer and marks dirty tile rows.
- **Non-Blocking RFB 3.3 Server (`EFI_TCP4_PROTOCOL`):** Handles RFB protocol handshake, pixel-format negotiation (`32-bit BGRX`, matching GOP natively!), `FramebufferUpdateRequest` incremental tile diffs, `PointerEvent`, and `KeyEvent`.
- **Chain-Boot & Shell Transparency:** Stays resident in `EfiBootServicesData` while launching `\EFI\BOOT\SHELL.EFI` (or `backplane-efi` / `bios-zork-efi`), letting you pilot any UEFI app remotely over TCP.

## Design & Architecture Notes

- **QEMU Hardware & Flags:** `-device virtio-net-pci,netdev=u0 -netdev user,id=u0,hostfwd=tcp::5901-:5900` lets macOS Screen Sharing (`vnc://127.0.0.1:5901`) connect directly to firmware!
- **Coarse Tile Dirty-Tracking:** Divide the screen into `32x32` pixel tiles tracked by a `[u64; 64]` bitmask so incremental VNC updates only transmit changed regions.
