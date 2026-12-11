# efi-launch-key

A bare-metal (`#![no_std]`, `#![no_main]`) physical-key authentication toy and hardware-token arcade deck written in Rust that communicates with a **USB CCID Smart Card Reader (`EFI_SMART_CARD_READER_PROTOCOL`)**—requiring you to physically insert, unlock with a PIN, and exchange raw ISO-7816 APDU packets with a smart card before firmware unlocks the system.

## Concept & Vibes

Government and enterprise laptops include `EFI_SMART_CARD_READER_PROTOCOL` for pre-boot PKI smart card login. `efi-launch-key` turns QEMU's emulated USB CCID smart card reader (`-device usb-ccid`) into a dramatic Cold War "Nuclear Launch Console" and physical arcade coin-op slot: booting drops you into a locked red-alert terminal waiting for card insertion (`SCardConnect`). Inserting a virtual smart card triggers an ATR (Answer-To-Reset) handshake, lets you punch a 4-digit PIN onto a clickable GOP keypad (`VERIFY` APDU `00 20 00 01`), and reads/writes persistent "Arcade Credits" or launch-authorization flags directly onto the smart card's simulated EEPROM!

### Design Rules & Anti-Goals
- **Tactile physical ceremony:** Card insertion, ATR byte inspection, PIN entry, and "Turn Key" confirmation should feel heavy, mechanical, and theatrical.
- **Anti-goals:** Not a full X.509 PIV/CAC middleware suite; speak clean, raw ISO-7816-4 APDUs (`SELECT`, `VERIFY`, `READ BINARY`, `UPDATE BINARY`).

## Key Features

- **ISO-7816 APDU Command Transceiver (`lib.rs`):** Zero-allocation builder/parser for Command APDUs (`CLA INS P1 P2 Lc Data Le`) and Response APDUs (`SW1 SW2` status words like `0x9000` OK vs. `0x63Cx` PIN retries remaining) sent via `SmartCardReader::transmit`.
- **Live Card Insertion & ATR Telemetry:** Polls reader slot status (`SCARD_PRESENT` / `SCARD_ABSENT`), decodes raw ATR historical bytes onto the HUD, and triggers dramatic screen transitions when the card is pulled mid-session.
- **On-Card EEPROM Save Slot:** Reads and updates a 64-byte high-score / launch-counter file stored on the smart card itself (`UPDATE BINARY`), making the virtual smart card image portable across completely different VMs and NVRAM files.

## Design & Architecture Notes

- **QEMU Hardware & Flags:** Attach QEMU's USB CCID bus and emulated smart card to `qemu-xhci`:
  ```sh
  -device usb-ccid \
  -device ccid-card-emulated,backend=certificates,cert1=...,cert2=...,cert3=...
  ```
  (Or pass a raw smart card socket backend for custom APDU scripting on macOS).
- **Firmware Traps & Edge Cases:**
  - Include a software ISO-7816 card simulator in `lib.rs` so host unit tests and QEMU builds without `nss` certificates can still test full APDU flows.
  - Lock the console immediately with a `"KEY REMOVED — ABORTING"` siren animation if `get_status` reports card removal while armed.
- **Upstream Shell Pressure-Test (`fb-ui` / `efi-shell`):** Exercises `fb-ui` numeric keypad widgets, status LED indicators, and `StackBuf` hex APDU trace logs.

## Acceptance Criteria

- [ ] Discovers `EFI_SMART_CARD_READER_PROTOCOL` on boot, detects card insertion/removal events, and displays decoded ATR bytes.
- [ ] Interactive GOP keypad sends ISO-7816 `VERIFY` APDUs and handles `0x9000` success vs. `0x63Cx` retry-counter responses.
- [ ] Reads and writes persistent credit/score bytes onto the smart card via `READ BINARY` / `UPDATE BINARY` APDUs.
- [ ] Pulling the smart card mid-session immediately revokes access and triggers a clean lockdown state.
- [ ] APDU framing, status-word decoding, and simulated card state machine pass `cargo test --lib` with `#![deny(unsafe_code)]`.
