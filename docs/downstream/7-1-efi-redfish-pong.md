# efi-redfish-pong

A bare-metal (`#![no_std]`, `#![no_main]`) HTTP/JSON client and collaborative scoreboard client written in Rust that drives **UEFI's built-in `EFI_HTTP_PROTOCOL` and `EFI_REST_JSON_STRUCTURE_PROTOCOL`**—parsing live JSON payloads natively via firmware DXE drivers with zero JSON crates in your Rust binary.

## Concept & Vibes

Enterprise servers embed a full HTTP client (`HttpDxe`) and a JSON-to-C-struct translator (`RestJsonStructureDxe`) so baseboard management controllers can speak Redfish REST APIs before an OS exists. `efi-redfish-pong` hijacks that enterprise management plumbing to turn firmware into a live REST-connected arcade terminal: it fires `HTTP GET` and `POST` requests at a tiny host JSON endpoint over QEMU user-mode networking, passes raw JSON responses into `EFI_REST_JSON_STRUCTURE_PROTOCOL::to_structure` to hydrate C-ABI Rust structs directly, and renders live global high scores, weather-driven background shaders, or turn-based multiplayer moves on GOP.

### Design Rules & Anti-Goals
- **Firmware-native JSON:** Let UEFI's `RestJsonStructure` DXE driver do the JSON parsing rather than pulling `serde_json` into `#![no_std]`.
- **Anti-goals:** Not a browser or general HTTP/2 client; stick to clean `HTTP/1.1` JSON endpoints (`<= 4 KB` payloads).

## Key Features

- **Native `EFI_HTTP_PROTOCOL` Request Pipeline:** Configures `EFI_HTTP_CONFIG_DATA` over IPv4 (`virtio-net-pci`), builds `EFI_HTTP_MESSAGE` headers/bodies, and polls `EFI_HTTP_TOKEN` completion events non-blockingly at 60 FPS.
- **Zero-Crate JSON-to-Struct Hydration:** Registers a `#[repr(C)]` interpreter schema with `EFI_REST_JSON_STRUCTURE_PROTOCOL` to convert incoming JSON strings directly into typed Rust structs (`WorldState`, `LeaderboardEntry`).
- **Interactive GOP Arcade & Live Feed (`usb-tablet` + Keyboard):** Play a crisp pre-boot mini-game whose difficulty/palette mutates based on live JSON host telemetry, and `POST` your run summary back to the host server when a round ends.

## Design & Architecture Notes

- **QEMU Hardware & Flags:** Uses standard QEMU SLIRP networking (`-device virtio-net-pci,netdev=u0 -netdev user,id=u0`), reaching the macOS host at `10.0.2.2`.
- **Firmware Traps & Edge Cases:**
  - Always clean up `EFI_REST_JSON_STRUCTURE_PROTOCOL` allocated C structures via `destructor()` after copying fields into owned `#![no_std]` types so DXE pool memory doesn't leak across frames.
  - Include an offline mock JSON fixture in `lib.rs` so host unit tests (`cargo test --lib`) and offline QEMU boots work seamlessly.
- **Upstream Shell Pressure-Test (`fb-ui` / `efi-shell`):** Exercises `efi-shell` async token polling and `fb-ui` tabular leaderboard rendering.

## Acceptance Criteria

- [ ] Initializes `EFI_HTTP_PROTOCOL` over `virtio-net-pci` in QEMU and completes `GET` / `POST` requests against a local host endpoint.
- [ ] Hydrates `#[repr(C)]` state structs from raw JSON payloads using `EFI_REST_JSON_STRUCTURE_PROTOCOL` without memory leaks.
- [ ] Renders live server state on GOP at 60 FPS and submits player actions/scores via `HTTP POST`.
- [ ] Gracefully falls back to offline mode when the host endpoint is unreachable.
- [ ] State reducers, HUD tables, and offline JSON fixtures pass `cargo test --lib` with `#![deny(unsafe_code)]`.
