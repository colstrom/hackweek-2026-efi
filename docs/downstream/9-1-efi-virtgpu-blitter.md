# efi-virtgpu-blitter

A bare-metal (`#![no_std]`, `#![no_main]`) **hardware-accelerated 2D/3D command-queue renderer** written in Rust that bypasses UEFI's slow CPU `GOP->Blt` software path by talking **directly to QEMU's `virtio-gpu-pci` Virtqueues (`EFI_PCI_IO_PROTOCOL`)**—creating hardware 2D resources, DMA backing stores, and `TRANSFER_TO_HOST_2D` / `RESOURCE_FLUSH` command rings before an OS boots.

## Concept & Vibes

Normally, UEFI `GraphicsOutput` (`GOP`) wraps `virtio-gpu-pci` behind a synchronous, single-threaded `Blt` call that copies pixels on the CPU. `efi-virtgpu-blitter` claims the `virtio-gpu-pci` device (`1AF4:1050`) directly via `PciIo`, sets up `controlq` and `cursorq` DMA Virtqueues, allocates multiple off-screen GPU surfaces (`RESOURCE_CREATE_2D`), and uses **QEMU's hardware cursor plane (`VIRTIO_GPU_CMD_MOVE_CURSOR`)** so your `usb-tablet` pointer glides at native host refresh rates even while the background shader renders at 15 FPS!

### Design Rules & Anti-Goals
- **Hardware cursor plane + multi-surface DMA:** Demonstrate zero-tearing page flipping and hardware cursor sprite updates via VirtIO control/cursor queues.
- **Anti-goals:** Avoid full `virgl` Gallium3D shader compilation (`virglrenderer` state setup is massive); stick to VirtIO-GPU 2D resource management, scanout binding, and hardware cursor planes.

## Key Features

- **Bare-Metal `virtio-gpu` Virtqueue Driver (`lib.rs`):** Constructs packed C-ABI `virtio_gpu_ctrl_hdr` commands (`GET_DISPLAY_INFO`, `RESOURCE_CREATE_2D`, `RESOURCE_ATTACH_BACKING`, `SET_SCANOUT`, `TRANSFER_TO_HOST_2D`, `RESOURCE_FLUSH`) over DMA-mapped pages.
- **Zero-Latency Hardware Cursor (`cursorq`):** Uploads custom 64x64 RGBA cursor sprites directly to QEMU's host window compositor via `UPDATE_CURSOR` / `MOVE_CURSOR` packets.
- **Double-Buffered Scanout Flipping:** Alternates between two GPU resource IDs (`res_id = 1` / `res_id = 2`) to eliminate scanline tearing during full-screen `4K` procedural animations.

## Design & Architecture Notes

- **QEMU Hardware & Flags:** Uses your existing `-device virtio-gpu-pci,addr=0x5` in `justfile`! Disconnect the existing UEFI `GraphicsOutput` driver (`boot::disconnect_controller`) before claiming `PciIo` exclusively, and reconnect it on `[Q]` exit.
- **Upstream Shell Pressure-Test (`efi-shell`):** Validates reusable VirtIO 1.0+ modern PCI capability parsing (`PCI_CAP_ID_VNDR`) shared with `efi-tracker-rs` (`virtio-sound`).
