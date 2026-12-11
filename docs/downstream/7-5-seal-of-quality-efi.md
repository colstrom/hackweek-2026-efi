# seal-of-quality-efi

A bare-metal (`#![no_std]`, `#![no_main]`) cryptographic cartridge authenticator and glitch-art toy written in Rust that uses **UEFI's built-in `EFI_PKCS7_VERIFY_PROTOCOL`** to verify detached cryptographic signatures on custom `.cart` level bundles from the EFI System Partition—rewarding signed carts with a golden **"OFFICIAL FIRMWARE SEAL OF QUALITY"** badge while booting unsigned/tampered carts in a glorious **corrupted "Bootleg Glitch Mode."**

## Concept & Vibes

UEFI Secure Boot relies on `EFI_PKCS7_VERIFY_PROTOCOL` (`Pkcs7VerifyDxe`) to validate detached PKCS#7 / CMS cryptographic signatures against trusted X.509 certificates. `seal-of-quality-efi` turns enterprise signature verification into a nostalgic 1990s console "Region Lock / Bootleg Detector" game: load `.cart` level/art files from `/CARTS` on the ESP alongside `.p7s` detached signatures, let firmware's native `VerifyBuffer` protocol validate them against an embedded developer X.509 cert (or `db` NVRAM keys), and either launch the cartridge cleanly with a shimmering gold seal or trigger intentional chromatic aberration, inverted palettes, and chaotic "PIRATED CART" physics modifiers when signature verification fails!

### Design Rules & Anti-Goals
- **Verification as gameplay, not a brick wall:** Failed signature checks never lock the user out—they unlock a chaotic, playable "Bootleg / Game Genie Glitch Mode" so tampering with `.cart` bytes in a hex editor is actively rewarded.
- **Anti-goals:** Do not modify real Secure Boot `PK`/`KEK`/`db` NVRAM variables; pass trusted X.509 DER certificates directly to `Pkcs7Verify::verify_buffer`.

## Key Features

- **Native `EFI_PKCS7_VERIFY_PROTOCOL` Cartridge Check:** Reads `/CARTS/<name>.cart` and `/CARTS/<name>.p7s` via `SimpleFileSystem` and runs `verify_buffer` against a compiled-in `const` X.509 DER certificate.
- **Dual-Mode Cartridge Runner (`Official` vs. `Bootleg Glitch`):**
  - *Verified (`EFI_SUCCESS`):* Displays an animated golden "OFFICIAL SEAL OF QUALITY" stamp on GOP and runs the cartridge's procedural pixel-art / mini-game payload cleanly.
  - *Tampered / Unsigned (`EFI_SECURITY_VIOLATION`):* Flashes a retro `"WARNING: UNLICENSED CARTRIDGE"` screen and injects deterministic scanline jitter, palette swaps, and gravity inversion into the cartridge runner.
- **Interactive Hex-Tamper Workbench (`[T]`):** Built-in single-byte bit-flipper right inside the cartridge picker so you can flip 1 bit of a valid `.cart` in RAM and immediately watch `EFI_PKCS7_VERIFY_PROTOCOL` catch the tamper and trigger Glitch Mode!

## Design & Architecture Notes

- **QEMU Hardware & Flags:** Works with standard `just run-aarch64` / `just run-x86_64` on EDK2 builds compiled with `Pkcs7VerifyDxe` (plus a deterministic SHA-256 fallback badge in `lib.rs` if a minimal OVMF build omits crypto DXEs).
- **Firmware Traps & Edge Cases:**
  - `Pkcs7Verify::verify_buffer` expects an array of pointers to DER-encoded X.509 certificates terminated by a `NULL` pointer (`[*const EfiCertX509; 2]`). Build this pointer table carefully inside the isolated UEFI adapter module.
- **Upstream Shell Pressure-Test (`fb-ui` / `efi-shell`):** Exercises `efi-shell` `SimpleFileSystem` directory listing (`/CARTS`) and `fb-ui` badge/stamp blitters.

## Acceptance Criteria

- [ ] Lists `.cart` bundles from `/CARTS` on the EFI System Partition via `EFI_SIMPLE_FILE_SYSTEM_PROTOCOL`.
- [ ] Verifies detached `.p7s` signatures using `EFI_PKCS7_VERIFY_PROTOCOL::verify_buffer` against an embedded X.509 DER certificate.
- [ ] Validly signed cartridges display the "Official Seal" and run cleanly; modified or unsigned cartridges trigger "Bootleg Glitch Mode" without crashing.
- [ ] Built-in 1-bit tamper toggle (`[T]`) demonstrates live cryptographic signature invalidation on demand.
- [ ] Cartridge format parser, glitch-shader transforms, and UI state pass `cargo test --lib` with `#![deny(unsafe_code)]`.
