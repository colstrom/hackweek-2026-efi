# efi-march-rs

A bare-metal (`#![no_std]`, `#![no_main]`) real-time Signed Distance Field (`SDF`) 3D raymarcher written in Rust that runs directly on **UEFI GOP**—waking up secondary CPU cores via `EFI_MP_SERVICES_PROTOCOL` to render 3D fractals with zero OS overhead.

## Concept

Without an OS kernel, there is no GPU driver, no Vulkan/Metal, and no thread scheduler—only raw CPU cores and a linear framebuffer. This project turns UEFI firmware into a 1990s-style demoscene workstation, rendering animated 3D SDF scenes (Mandelbulb fractals, infinite reflective torus grids, morphing primitives) using fixed-point or software-assisted math distributed across all available vCPUs.

## Key Features

- **UEFI Multiprocessing (`EFI_MP_SERVICES_PROTOCOL`):** Discovers Application Processors (`APs`) at startup and dispatches horizontal screen tile bands across all cores in parallel using lock-free atomic work queues (`AtomicUsize` tile counter).
- **Zero-Allocation `no_std` Math & SDF Engine:** Custom fixed-point (`16.16` / `20.12`) or `libm`-backed vector/matrix math, analytical SDF normals, soft shadows, ambient occlusion, and reflection bounces.
- **Interactive Camera & Scene Controls:** Orbit/fly camera via `usb-tablet` drag + `WASD`, toggleable scenes (`Mandelbulb`, `Infinite Pillars`, `Metaballs`), and adaptive resolution scaling (`1x`, `2x`, `4x` pixel blocks) to maintain interactive framerates.
- **Per-Core Telemetry Overlay:** Live HUD displaying active core count, per-tile render latency in microseconds, total frame time, and GOP resolution.

## Design & Architecture Notes

- **SMP Safety in UEFI:** `EFI_MP_SERVICES_PROTOCOL::StartupAllAPs` executes a C-ABI function pointer on each AP until completion. Keep AP workers 100% pure (`#![deny(unsafe_code)]` inside the tile shader), touching only disjoint mutable slices or `AtomicU32` pixel buffers, and never calling UEFI Boot Services from an AP.
- **QEMU SMP Flag:** Add `-smp 4` (or `-smp 8`) to QEMU launch flags to see linear speedup across cores.
- **SIMD Optimization Path:** Structure ray packet evaluation (4 rays at a time) so `core::arch::aarch64` NEON or `core::arch::x86_64` SSE2 intrinsics can be dropped in cleanly.

## Acceptance Criteria

- [ ] Enumerates all vCPUs via `MpServices` on boot and displays active core count in the HUD.
- [ ] Renders a shaded 3D SDF scene with specular highlights and soft shadows at >= 30 FPS on `aarch64` HVF (`-smp 4`).
- [ ] Toggling single-core (`[1]`) vs. all-core (`[A]`) rendering dynamically demonstrates measurable frame-time speedup in the HUD.
- [ ] Dragging with `usb-tablet` smoothly orbits the 3D camera around the scene without tearing or data races.
- [ ] Core SDF raymarcher compiles and passes unit tests on the host (`cargo test --lib`) by rendering a headless PPM/buffer snapshot.
