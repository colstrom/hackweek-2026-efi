# Downstream Blueprint Prompts & Concept-in-a-Box Template

Potential prompts to generate and normalize bare-metal UEFI project concepts for `docs/downstream/`.

---

## 1. Seed Prompt (Starting a New Concept Brainstorm)

```text
I’m building a collection of whimsical, unconventional, "because we can" bare-metal Rust projects running directly inside **UEFI firmware** (`#![no_std]`, `#![no_main]`) on QEMU (`aarch64` with macOS HVF + `x86_64`).

### My Engineering Vibe & Stack Constraints
- **Philosophy:** Old-school hacker whimsy over hustle-culture practicality—taking obscure hardware/firmware specs and building weird, tactile, joyful toys with flight-controller-grade engineering.
- **Architecture:** Strict separation between a platform-agnostic `#![no_std]` core (`lib.rs`, host-testable via `cargo nextest` / `cargo test --lib` with zero `unsafe`) and thin UEFI protocol adapters (`src/main.rs` + `src/uefi/*`).
- **Invariants:**
  - `#![deny(unsafe_code)]` by default; any unavoidable `unsafe` isolated behind narrow modules with `#[expect(..., reason = "...")]`.
  - No ambient panics (`unwrap_used = "warn"`, `panic = "warn"`); domain invariants enforced via types (`bounded-integer`, `bitflags`, `NonZeroUsize`, `bytemuck`, `strum`, `thiserror`).
  - End-to-end `BGRX` `Pixel` layout matching UEFI GOP `BltPixel`, integer UI scaling, and hardware cycle-counter (`CNTVCT_EL0` / `RDTSC`) frame pacing.
  - QEMU dev loop on macOS (`justfile` with `pflash` OVMF/AAVMF vars, `virtio-gpu-pci`, `qemu-xhci`, `usb-kbd`, `usb-tablet`).
- **Strategic Goal:** I am deliberately building several distinct downstream projects *before* extracting shared libraries (`fb-ui` without `alloc`, `efi-shell` with `alloc`) so real friction and overlap dictate the right abstractions—never premature frameworks.

### What I Want From You Today
1. **No implementation code yet**—we are designing, exploring obscure UEFI protocols/quirks, and writing self-contained **Concept-in-a-Box `README.md` blueprints**.
2. Every blueprint must follow the exact **Concept-in-a-Box Template** below, grounding each idea in specific UEFI protocols, QEMU virtual hardware flags, `#![no_std]` data structures, and concrete acceptance criteria.
3. Highlight any emerging overlap or friction points that pressure-test our future `fb-ui` and `efi-shell` boundaries.
```

---

## 2. Brain-Dump Distiller Prompt

```text
Normalize these notes into the Concept-in-a-Box README.md template without losing any of the domain nuance, mechanics, or starter milestones, and note what new overlap it reveals for fb-ui and efi-shell.
```

---

## 3. Concept-in-a-Box Blueprint Template

```markdown
# <crate-name-efi>

A bare-metal (`#![no_std]`, `#![no_main]`) **<1-line punchy description>** written in Rust that runs directly inside **UEFI firmware**—using **`<PRIMARY_UEFI_PROTOCOL>`** and **`<SECONDARY_HARDWARE/PROTOCOL>`** before an operating system ever boots.

## Concept & Vibes

<2–3 short paragraphs explaining:
1. What this protocol/hardware feature is normally used for in boring enterprise life.
2. The whimsical inversion ("why would you put THAT in firmware?").
3. What the tactile user experience feels like in the first 10 seconds after QEMU boots.>

### Design Rules & Anti-Goals
- **Core invariant / feel:** <What makes it fun, tactile, or weirdly authentic?>
- **Anti-goals:** <What we are deliberately NOT building so scope stays hack-week sized.>

## Key Features

- **<Feature 1 — Core `#![no_std]` Engine (`lib.rs`)>:** <Data structures, bounded types, zero-alloc or dense-ID arena design, and deterministic simulation rules.>
- **<Feature 2 — UEFI Protocol / Hardware Integration>:** <Exact UEFI protocol calls, async completion tokens / DMA / BAR mapping, and graceful fallbacks.>
- **<Feature 3 — Interactive GOP & Input UX>:** <How `usb-tablet` pointer tools, `SimpleTextInput` / USB HID keyboard, and `BGRX` `Canvas` rendering come together.>
- **<Feature 4 — Persistence / Multi-Boot Twist>:** <How NVRAM variables (`NON_VOLATILE`), `SimpleFileSystem`, warm-reset capsules, or multi-VM state make reboots part of the toy.>

## Design & Architecture Notes

- **QEMU Hardware & Flags:** <Exact `-device`, `-object`, `-drive`, or `-netdev` flags needed in `justfile` on macOS Apple Silicon.>
- **Firmware Traps & Edge Cases:** <Watchdog timer, NVRAM quota limits, DMA alignment, cache coherency, or `aarch64` vs. `x86_64` differences.>
- **Upstream Shell Pressure-Test (`fb-ui` / `efi-shell`):** <Which reusable primitives this project exercises or stretches—e.g., sub-rect clipping, microsecond frame pacing, `DocumentStore`, PCI BAR helpers.>

## Acceptance Criteria

- [ ] <Hardware/Protocol boot milestone: discovers and initializes target UEFI protocol(s) on `aarch64` HVF and `x86_64` TCG.>
- [ ] <Core interactive loop milestone: renders at target cadence on GOP and responds cleanly to `usb-tablet` and/or keyboard input.>
- [ ] <Persistence/Twist milestone: state survives reboot, triggers hardware behavior, or communicates across VMs as designed.>
- [ ] <Safety & cleanup milestone: disarms watchdogs/IRQs cleanly on exit without corrupting NVRAM or virtual disks.>
- [ ] <Host testability milestone: `#![no_std]` core logic in `lib.rs` passes `cargo nextest run` / `cargo test --lib` with `#![deny(unsafe_code)]`.>
```
