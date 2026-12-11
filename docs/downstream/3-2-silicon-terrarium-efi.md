# silicon-terrarium-efi

A bare-metal (`#![no_std]`, `#![no_main]`) living pixel-art ecosystem and hardware-topology aquarium written in Rust that inspects **ACPI firmware tables (`RSDP`/`XSDT`/`FACP`/`MADT`) and PCI bus enumeration (`EFI_PCI_IO_PROTOCOL`)** to populate a self-sustaining terrarium before an OS loads.

## Concept

When firmware boots, it discovers every bridge, controller, and interrupt line on the motherboard and publishes them in ACPI tables and PCI configuration space. Instead of dumping a dry `lspci` list, `silicon-terrarium-efi` turns your machine's physical bus architecture into a cross-section ant-farm / aquarium: PCI bridges become stone arches, USB/VirtIO endpoints become glowing sea anemones, CPU cores become swimming koi fish, and live cycle-counter jitter drives ambient water currents.

## Key Features

- **Zero-Allocation ACPI & PCI Topology Scanner:** Walks the UEFI Configuration Table (`ConfigTableGuid::ACPI2`) to parse `XSDT`, `FACP`, and `MADT` (discovering local APICs / GIC CPU interfaces) alongside `PciIo` device class/vendor IDs (`0x1AF4` VirtIO, `0x8086` Intel, etc.).
- **Topology-Driven Procedural Biome (`lib.rs`):** Deterministically lays out terrain strata, bridge arches, and flora based on discovered bus numbers, BAR sizes, and interrupt pins.
- **Autonomous Pixel-Art Fauna:** Tiny finite-state creatures (`BusCrab`, `IrqFirefly`, `CacheSnail`, `CoreKoi`) that swim, perch on PCI bridges, scatter when you click with `usb-tablet`, and flock toward food pellets you drop into the tank.
- **X-Ray Hardware Overlay (`[X]`):** Toggles holographic callout lines connecting each creature or rock formation directly to its real PCI `bus:dev.fn` address or MADT processor ID.

## Design & Architecture Notes

- **Safe Firmware Table Validation:** Verify ACPI SDT headers (`signature`, `length`, and 8-bit checksum `== 0`) via bounded slice reads before parsing sub-tables so malformed firmware tables never panic.
- **Rich QEMU Topology:** Adding multiple VirtIO devices (`virtio-gpu-pci`, `virtio-net-pci`, `virtio-rng-pci`, `qemu-xhci`) in `justfile` immediately populates the tank with diverse hardware species.
- **Deterministic Simulation Core:** Pass a parsed `HardwareManifest` struct into `TerrariumSim::new(manifest)` in `lib.rs` so host unit tests can simulate minimal or maxed-out server topologies.

## Acceptance Criteria

- [ ] Parses ACPI `XSDT`/`MADT` entries and enumerates `EFI_PCI_IO_PROTOCOL` handles on both `aarch64` and `x86_64` QEMU targets.
- [ ] Renders a 60 FPS pixel-art terrarium whose terrain structures and creature population reflect the actual discovered PCI devices and CPU cores.
- [ ] Left-clicking with `usb-tablet` drops food pellets that nearby creatures swim toward and eat; right-clicking taps the glass and startles them.
- [ ] Toggling X-Ray mode (`[X]`) labels each terrain feature and creature with its live PCI vendor/device ID or APIC/GIC core ID.
- [ ] ACPI header checksum verification and creature AI pass `cargo test --lib` with zero `unsafe` blocks.


