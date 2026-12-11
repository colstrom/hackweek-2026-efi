# nvram-vault-efi

A bare-metal (`#![no_std]`, `#![no_main]`) encrypted dead-drop and secret notepad written in Rust that hides sensitive notes inside **UEFI NVRAM variables**, completely invisible to disk forensics and standard OS filesystems.

## Concept

Even if someone images your entire virtual hard drive or inspects every partition on the EFI System Partition, nothing is stored on disk. `nvram-vault-efi` encrypts short text notes using a passphrase-derived key and scatters them across camouflaged UEFI NVRAM runtime variables (disguised as innocuous hardware calibration blobs like `ThermalZoneCalib0` or `PcieLinkTrainingData`), accessible only via a secret pre-boot key chord.

## Key Features

- **Decoy Splash & Secret Knock:** Boots into a mundane, convincing fake diagnostic screen (`"Memory Training & ACPI Check... OK"`) that exits after 2 seconds—unless the user enters a secret Konami-style key sequence or holds a specific chord (`Ctrl+Alt+V`) to unlock the vault UI.
- **Pure-Rust `no_std` Authenticated Encryption:** Uses `chacha20poly1305` (with `default-features = false`) and a `blake2` / `sha2` key-derivation loop over a user-entered passphrase + hardware NVRAM salt to encrypt and authenticate note chunks.
- **Chunked NVRAM Scatter Storage:** Splits encrypted payloads across multiple small (`<= 256` byte) NVRAM variables under realistic vendor GUIDs with dummy header bytes so `efivar` / `dmpstore` dumps look like routine firmware telemetry.
- **Minimalist Pre-Boot Text Editor:** Custom zero-allocation gap-buffer or fixed `[u8; 2048]` text editor rendered with crisp 8x8 bitmap typography, supporting cursor navigation, passphrase locking, and one-key secure wipe (`[Ctrl+W]`).

## Design & Architecture Notes

- **Zero-Heap Secret Hygiene:** Store passphrases and decrypted plaintext buffers in fixed stack/struct arrays wrapped in `zeroize::Zeroize` (`default-features = false`) so sensitive memory is scrubbed immediately on lock, timeout, or exit.
- **Variable Quota Awareness:** Real SPI flash NVRAM is small (often 64 KB–256 KB total), and QEMU's `OVMF_VARS.fd` enforces strict variable storage limits. Cap vault capacity to 4 KB (16 x 256-byte chunks) and display live NVRAM flash usage in the HUD.
- **Panic-Free Parsing:** Because firmware variables can be modified externally, treat all NVRAM reads as untrusted byte slices (`bytemuck::try_from_bytes` + Poly1305 MAC verification before displaying anything).

## Acceptance Criteria

- [ ] Boots to a plausible hardware diagnostic decoy screen that auto-exits after a short timeout unless the secret unlock sequence is entered.
- [ ] Wrong passphrases fail Poly1305 authentication cleanly without revealing whether valid vault chunks exist.
- [ ] Creating, editing, and saving a secret note persists across QEMU reboots (`OVMF_VARS.fd` / `AAVMF_VARS.fd`) with zero files written to the ESP virtual disk.
- [ ] Triggering Secure Wipe (`Ctrl+W`) deletes all vault NVRAM variables (`set_variable` with empty data) and zeroes in-memory buffers.
- [ ] Encryption, chunking, and tampered-ciphertext rejection pass host unit tests (`cargo test --lib`).
