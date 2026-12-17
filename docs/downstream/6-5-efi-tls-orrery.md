# efi-tls-orrery

A bare-metal (`#![no_std]`, `#![no_main]`) cryptographic handshake visualizer and X.509 star-chart generator written in Rust that drives **UEFI's built-in `EFI_TLS_PROTOCOL` & `EFI_TLS_CONFIGURATION_PROTOCOL`** over `TCP4` to turn live TLS 1.2/1.3 handshakes into an interactive brass-and-neon planetary orrery before an OS boots.

## Concept & Vibes

Modern EDK2 firmware bundles a full TLS stack (`TlsDxe`, backed by OpenSSL 3.5.1 in `edk2-stable202608`) to support HTTPS network booting. `efi-tls-orrery` uses `EFI_TLS_SERVICE_BINDING_PROTOCOL` + `EFI_TCP4_PROTOCOL` to initiate real TLS handshakes with configurable endpoints and turns the invisible cryptographic choreography into a mechanical planetarium on GOP: each handshake phase (`ClientHello`, `ServerHello`, `CertificateVerify`, `Finished`) ignites an orbital ring, while the server's X.509 certificate public key and negotiated cipher suite determine the number of moons, orbital eccentricities, and spectral colors of the rendered star system.

### Design Rules & Anti-Goals
- **Cryptographic spectacle:** Make key exchange, cipher negotiation, and certificate chains visually legible and hypnotic without needing Wireshark.
- **Anti-goals:** Not a general-purpose HTTPS web client; close the socket cleanly right after inspecting the handshake and certificate metadata.

## Key Features

- **Bare-Metal UEFI TLS + TCP4 State Machine:** Chains `Tcp4` transport I/O with `EfiTlsProtocol::build_response_packet` / `process_packet` to drive non-blocking TLS handshakes without blocking the 60 FPS animation loop.
- **X.509 Certificate Orrery Generator (`lib.rs`):** Parses ASN.1 DER certificate fields (subject CN, validity window, public key modulus/curve bytes, SHA-256 fingerprint) into deterministic orbital mechanics and constellation lines.
- **Interactive Telescope Inspection (`usb-tablet`):** Click any orbiting planet/moon to inspect the underlying TLS extension, cipher suite (`TLS_AES_128_GCM_SHA256`), or certificate field that spawned it.
- **NVRAM Star-Chart Atlas:** Saves discovered server certificate fingerprints and generated solar-system seeds into UEFI NVRAM so you can revisit previously scanned endpoints offline.

## Design & Architecture Notes

- **QEMU Hardware & Flags:** Standard `-device virtio-net-pci,netdev=u0 -netdev user,id=u0` (QEMU SLIRP user-mode networking works out of the box on macOS with zero root privileges or bridge setup!).
- **Firmware Traps & Edge Cases (`edk2-stable202608`):**
  - `edk2-stable202608` upgrades `CryptoPkg` to **OpenSSL 3.5.1**, enabling modern TLS 1.3 cipher suites and curves against live internet endpoints without choking on deprecated handshake extensions.
  - In QEMU/OVMF without pre-enrolled CA certs, configure `EFI_TLS_VERIFY_NONE` via `EFI_TLS_CONFIGURATION_PROTOCOL` (explicitly displayed as an `"UNVERIFIED / OBSERVATION MODE"` badge on the HUD) so handshakes complete against any test host.
  - Include a built-in loopback/recorded TLS handshake replay mode in `lib.rs` so host unit tests and offline runs work deterministically.
- **Upstream Shell Pressure-Test (`fb-ui` / `efi-shell`):** Stretches `fb-ui` with anti-aliased/pixel circles, orbital ellipses, and multi-line inspection cards.

## Acceptance Criteria

- [ ] Acquires DHCP via `EFI_DHCP4_PROTOCOL` over QEMU user-mode networking (`virtio-net-pci`) and completes a real TLS handshake via `EFI_TLS_PROTOCOL`.
- [ ] Renders a 60 FPS animated solar system whose planets, rings, and colors are deterministically derived from the server's X.509 certificate and cipher suite.
- [ ] Clicking any celestial body with `usb-tablet` reveals the exact TLS handshake parameter or certificate field it represents.
- [ ] Saves scanned endpoint star-charts to UEFI NVRAM for offline viewing across reboots.
- [ ] ASN.1 DER certificate extractor, orbital math, and replay fixtures pass `cargo test --lib` with `#![deny(unsafe_code)]`.
