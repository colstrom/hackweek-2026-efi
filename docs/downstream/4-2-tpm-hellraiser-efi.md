# tpm-hellraiser-efi

A bare-metal (`#![no_std]`, `#![no_main]`) cryptographic puzzle box and tamper-evident vault written in Rust that communicates directly with a **TPM 2.0 (`EFI_TCG2_PROTOCOL` / QEMU `swtpm`)** before an OS loads to bind game progression to hardware Platform Configuration Registers (`PCRs`).

## Concept

TPM 2.0 chips are usually invisible enterprise security coprocessors that silently measure bootloaders. `tpm-hellraiser-efi` turns a TPM 2.0 into a mechanical *Hellraiser*-style puzzle box: the firmware renders an interactive 3D-projected rotating glyph cube on GOP where each face rotation or lever pull sends real `TPM2_PCR_Extend` commands to PCR bank 16 (the debug/application PCR). Only when you discover the right sequence of state transitions does the SHA-256 PCR digest match the sealed policy required to unseal (`TPM2_Unseal`) the hidden payload stored in NVRAM.

## Key Features

- **Bare-Metal TPM 2.0 Command Builder (`lib.rs`):** Zero-allocation big-endian marshaler/unmarshaler for raw TPM 2.0 command frames (`TPM2_GetRandom`, `TPM2_PCR_Read`, `TPM2_PCR_Extend`, `TPM2_Create`, `TPM2_Unseal`) submitted over `EFI_TCG2_PROTOCOL::submit_command`.
- **Live PCR Register Visualizer:** Displays real-time 256-bit SHA-256 PCR digests shifting across the HUD with every move you make on the puzzle cube.
- **Interactive GOP Puzzle Cube (`usb-tablet` + Keyboard):** Rotate rings, toggle pins, and commit state transitions (`[E] EXTEND`) while watching the cryptographic avalanche effect ripple across the display.
- **Tamper-Evident NVRAM Sealed Blobs:** Stores sealed TPM2B private/public key blobs in UEFI NVRAM so the puzzle state and unseal policy persist across reboots.

## Design & Architecture Notes

- **QEMU `swtpm` Integration:** Add a `just` helper starting `swtpm socket --tpm2` and passing `-chardev socket,id=chrtpm,path=/tmp/swtpm-sock -tpmdev emulator,id=tpm0,chardev=chrtpm -device tpm-tis-device,tpmdev=tpm0` (works on both `aarch64` `virt` and `x86_64` `q35`).
- **Use Application PCRs (`PCR 16` or `PCR 23`):** Extend only debug/application PCRs (`16` or `23`) so you don't interfere with firmware boot measurements (`PCR 0..=7`), and provide a `[R]` reset command (`TPM2_PCR_Reset`) to restart the puzzle cleanly.
- **Pure-Rust Command Framing:** Keep all TPM2 byte-packing and response parsing inside `#![no_std]` `lib.rs` with zero heap allocations.

## Acceptance Criteria

- [ ] Discovers `EFI_TCG2_PROTOCOL` on boot, queries TPM capability properties, and reads live SHA-256 PCR banks.
- [ ] Interacting with the on-screen puzzle mechanism submits real `TPM2_PCR_Extend` commands to `PCR 16` and updates the displayed digest in real time.
- [ ] Executing the target move sequence reaches the expected PCR digest and successfully unseals a hidden message/reward via `TPM2_Unseal`.
- [ ] Attempting to unseal with any wrong move sequence fails cleanly with `TPM_RC_POLICY_FAIL`, visualized on the HUD.
- [ ] TPM2 command serialization and response parsers pass `cargo test --lib` with zero `unsafe` blocks.
