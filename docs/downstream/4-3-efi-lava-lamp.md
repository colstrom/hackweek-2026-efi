# efi-lava-lamp

A bare-metal (`#![no_std]`, `#![no_main]`) physical-entropy visualizer and cryptographic hash-art toy written in Rust that harvests randomness from **`EFI_RNG_PROTOCOL` (`virtio-rng-pci`)**, USB HID pointer jitter, and CPU cycle-counter drift to drive a real-time plasma lava lamp and vanity hash miner.

## Concept

Inspired by Cloudflare's wall of lava lamps used to seed internet encryption, `efi-lava-lamp` flips the pipeline upside down: it pulls raw hardware entropy from `EFI_RNG_PROTOCOL`, mixes it with human mouse jitter and `CNTVCT_EL0`/`RDTSC` timing noise, uses that entropy pool to perturb a real-time metaball/plasma fluid simulation on GOP, and feeds rendered pixel rows into **`EFI_HASH2_PROTOCOL`** (or a `no_std` SHA-256 fallback) to hunt for rare leading-zero "lucky frames" saved to NVRAM.

## Key Features

- **Multi-Source Bare-Metal Entropy Pool (`lib.rs`):** Combines `EFI_RNG_PROTOCOL::get_rng` bytes, `usb-tablet` coordinate deltas, and low-order CPU cycle-counter jitter into a continuous ChaCha20/Keccak sponge.
- **60 FPS Software Plasma & Metaball Shader:** Renders buoyant, merging thermal blobs on GOP whose buoyancy, splits, and color shifts are driven directly by live entropy spikes.
- **Background "Lucky Frame" Hash Hunter:** Hashes each rendered frame's state vector using `EFI_HASH2_PROTOCOL` (`SHA-256`); whenever a frame's digest hits >= 16 leading zero bits, it captures a miniature thumbnail palette + nonce into an NVRAM "Hall of Rare States."
- **Entropy Telemetry & RNG Algorithm Switcher:** Displays live Shannon entropy estimates (bits/byte), total hashes computed, and lets you cycle between `EFI_RNG_PROTOCOL` algorithms (`Raw`, `SP800-90-CTR`, `NIST`).

## Design & Architecture Notes

- **QEMU Hardware RNG:** Add `-object rng-random,id=rng0,filename=/dev/urandom -device virtio-rng-pci,rng=rng0` to QEMU flags so `EFI_RNG_PROTOCOL` is backed directly by macOS's hardware CSPRNG.
- **Graceful Protocol Fallback:** If `EFI_HASH2_PROTOCOL` isn't exposed by a particular EDK2 build, transparently fall back to a compact `const`-friendly SHA-256 implementation in `lib.rs`.
- **NVRAM Trophy Case:** Store the top 8 rarest frame seeds (nonce + leading-zero count + palette) in a fixed-size `bytemuck::Pod` struct in NVRAM so you can re-render any discovered "lucky frame" on demand.

## Acceptance Criteria

- [ ] Locates `EFI_RNG_PROTOCOL` on boot and continuously drains hardware entropy bytes into the simulation sponge.
- [ ] Renders a smooth 60 FPS metaball/plasma lava lamp whose fluid turbulence visibly responds to both hardware RNG bursts and `usb-tablet` stirring.
- [ ] Computes real-time SHA-256 digests over frame states and automatically logs rare leading-zero "lucky frames" to UEFI NVRAM.
- [ ] Allows browsing and re-rendering saved NVRAM lucky frames via keyboard or clickable HUD badges.
- [ ] Entropy sponge, metaball field math, and lucky-frame serialization pass `cargo test --lib` with zero `unsafe` blocks.
