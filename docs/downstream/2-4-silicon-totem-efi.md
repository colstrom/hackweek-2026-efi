# silicon-totem-efi

A bare-metal (`#![no_std]`, `#![no_main]`) deterministic generative art and visual synthesizer written in Rust that reads **physical monitor EDID data (`EFI_EDID_ACTIVE_PROTOCOL`) and SMBIOS hardware tables** to grow a unique geometric "organism" or mandala specific to the exact machine it boots on.

## Concept

Every computer has subtle hardware fingerprints baked into its firmware tables: monitor manufacturer IDs, native chromaticity coordinates, serial numbers, SMBIOS UUIDs, and cache sizes. `silicon-totem-efi` harvests those raw firmware bytes at boot, hashes them into a deterministic genetic seed, and renders a living, breathing geometric totem—symmetric L-system flora, stained-glass Voronoi mandalas, or harmonic Lissajous knots—that belongs uniquely to that machine.

## Key Features

- **Firmware Hardware Fingerprint Harvester:** Reads `EFI_EDID_ACTIVE_PROTOCOL` (display panel model, week/year of manufacture, gamma, and RGB chromaticity points) alongside `EFI_SMBIOS_PROTOCOL` / System Table vendor strings to build a 256-bit hardware DNA seed.
- **EDID-Calibrated Color Palettes:** Derives harmonious 5-color palettes directly from the monitor's advertised CIE `x, y` color primaries and gamma curve.
- **Zero-Allocation Geometric Organism Renderer:** Pure fixed-point `no_std` polar coordinate plotter, symmetric kaleidoscope mirror blitter, and organic growth animation driven by `FrameClock`.
- **Interactive Inspection & "Breed" Mode:** Hovering with `usb-tablet` reveals which hardware byte generated each petal, ring, or harmonic ratio; pressing `Space` mutates the seed or blends it with a user-entered string.

## Design & Architecture Notes

- **QEMU EDID Customization:** QEMU's `virtio-gpu-pci` supports custom EDID parameters (`edid=on,xres=...,yres=...` or injecting custom EDID blobs), letting you test how different virtual monitors produce completely different visual organisms.
- **Safe Firmware Table Parsing:** Parse raw EDID 1.3/1.4 128-byte blocks and SMBIOS structures defensively using bounded slice indexing and checksum validation (`sum % 256 == 0`), falling back gracefully if a protocol is absent.
- **Deterministic Core (`lib.rs`):** Pass `[u8; 32]` DNA seeds into `TotemSim::new(dna)` so identical seeds produce identical art across `aarch64`, `x86_64`, and host unit tests.

## Acceptance Criteria

- [ ] Locates and parses `EFI_EDID_ACTIVE_PROTOCOL` (and/or SMBIOS firmware tables) on boot, logging the extracted display manufacturer and serial metadata.
- [ ] Generates a distinct, animated geometric mandala/organism whose symmetry order, color palette, and motion harmonics are deterministically derived from the hardware fingerprint.
- [ ] Booting two QEMU VMs with different virtual display configurations produces visibly distinct totems.
- [ ] Includes an "Inspect DNA (`[D]`)" HUD overlay mapping each visual trait back to its source firmware field.
- [ ] EDID block parser and deterministic art generator pass `cargo test --lib` with zero `unsafe` blocks.

