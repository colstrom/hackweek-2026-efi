# efi-regex-golf

A bare-metal (`#![no_std]`, `#![no_main]`) generative L-system garden and interactive "Regex Golf" puzzle terminal written in Rust powered by **UEFI's bizarre built-in `EFI_REGULAR_EXPRESSION_PROTOCOL`**—proving that firmware ships with a full regex engine before your kernel even loads.

## Concept & Vibes

Most systems engineers have no idea that the UEFI 2.5+ specification includes `EFI_REGULAR_EXPRESSION_PROTOCOL`, complete with POSIX Extended, Perl, and ECMA regex syntax engines built right into firmware DXE drivers. `efi-regex-golf` celebrates this absurdity with two switchable modes: a crisp retro **Regex Golf** puzzle terminal where you craft minimal patterns to match "Good" strings while rejecting "Evil" strings using firmware's native `MatchString` call, and a **Regex L-System Terrarium** where rewriting rules transform axiom strings across generations to grow procedural pixel-art trees, ferns, and coral on GOP.

### Design Rules & Anti-Goals
- **Zero external regex crates in UEFI mode:** Delegate pattern compilation and matching directly to `EFI_REGULAR_EXPRESSION_PROTOCOL` so the firmware driver does the heavy lifting.
- **Anti-goals:** Not a full text editor; keep pattern input crisp with an on-screen symbol palette (`.*+?[]()|^$\d\w`) clickable via `usb-tablet`.

## Key Features

- **Native `EFI_REGULAR_EXPRESSION_PROTOCOL` Adapter:** Queries `GetInfo` for supported syntax types (`EFI_REGEX_SYNTAX_TYPE_ECMA_262_GUID` / `POSIX_EXTENDED`) and wraps `MatchString` in a clean `#![no_std]` trait.
- **Mode 1 — Pre-Boot Regex Golf (`[1]`):** 12 curated puzzle stages (`"Star Wars vs. Star Trek"`, `"Even Binary"`, `"Palindrome Pairs"`) with live green/red match indicators updating on every keystroke or `usb-tablet` symbol click, plus NVRAM par-length leaderboards.
- **Mode 2 — Generative L-System Flora (`[2]`):** Uses iterative string rewriting and regex-matched growth triggers to render symmetric branching pixel plants on GOP, letting you tweak branching angles, colors, and rewrite axioms live.

## Design & Architecture Notes

- **QEMU Hardware & Flags:** Standard `just run-aarch64` / `just run-x86_64` (EDK2 builds include `RegularExpressionDxe` by default). Include a lightweight `#![no_std]` glob/matcher fallback in `lib.rs` for host `cargo test --lib` or stripped firmware images.
- **Firmware Traps & Edge Cases:**
  - `EFI_REGULAR_EXPRESSION_PROTOCOL::MatchString` expects null-terminated `CHAR16` (`UCS-2`) strings for both pattern and subject; convert ASCII inputs on the stack using a fixed `[u16; 128]` buffer (`StackBuf16`) to avoid heap churn on every keystroke.
  - Guard against pathological backtracking patterns by capping pattern length to 64 characters.
- **Upstream Shell Pressure-Test (`fb-ui` / `efi-shell`):** Stretches `fb-ui` with a reusable on-screen text-input box, cursor caret rendering, and line-drawing turtle graphics.

## Acceptance Criteria

- [ ] Discovers `EFI_REGULAR_EXPRESSION_PROTOCOL` on boot, logs supported regex syntax GUIDs, and evaluates patterns via `MatchString`.
- [ ] Regex Golf mode evaluates all test cases live as the user types or clicks regex tokens with `usb-tablet`, saving shortest-pattern records to NVRAM.
- [ ] L-System Flora mode renders multi-generation branching pixel plants on GOP at 60 FPS with interactive angle/seed controls.
- [ ] Zero heap allocations occur during per-keystroke regex evaluation (`StackBuf16` UCS-2 conversion).
- [ ] L-system turtle graphics, puzzle definitions, and fallback matcher pass `cargo test --lib` with `#![deny(unsafe_code)]`.
