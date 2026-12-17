# Downstream UEFI Catalog (`docs/downstream`)

> *36 bare-metal (`#![no_std]`, `#![no_main]`) Rust UEFI experiments designed to pressure-test `fb-ui` and `efi-shell` before extracting them from `hackweek-2026-efi`.*

---

## 1. Directory Map

| Document | Purpose |
| :--- | :--- |
| **[`INDEX.md`](./INDEX.md)** | **Master Catalog by Domain & Effort:** All 36 projects grouped into 6 functional domains and sorted from `S` (1–2 sessions) to `XL` (multi-week). |
| **[`SPEC_AND_EDK2_AUDIT.md`](./SPEC_AND_EDK2_AUDIT.md)** | **UEFI Spec & Firmware Readiness:** Maps every entry to UEFI 2.11 / PI / Shell spec sections, stock `edk2-stable202608` (`ArmVirtQemu` vs. `OvmfPkg`) DXE availability, QEMU `11.2.0` device flags, and `uefi` / `uefi-raw` crate coverage. |
| **[`CONSTRAINT_AND_HARDWARE_MATRIX.md`](./CONSTRAINT_AND_HARDWARE_MATRIX.md)** | **Runtime Constraints & Bare-Metal Survival:** Evaluates `alloc` profile, float/FPU usage, `unsafe` surface, headless serial support, host testability, persistence, and real-hardware survival (`HP Z640` + `Quadro K2200`). |
| **[`IDEATION_LINEAGE.md`](./IDEATION_LINEAGE.md)** | **Provenance & Priming Chains:** Documents the orthogonal `0-*` (concept → UEFI) vs. `1-*..9-*` (protocol → toy) tracks and cross-batch idea mutations so filenames do not have to carry chronological metadata forever. |
| **[`upstream-shell-extraction.md`](./upstream-shell-extraction.md)** | **Extraction Blueprint (`fb-ui` + `efi-shell`):** Maps recurring downstream friction points (`Canvas` stride/clipping, full ASCII, `PinnedToken<T>`, `DmaSlice<ALIGN>`) onto the target crate split. |
| **[`other-ideas.md`](./other-ideas.md)** | **Early Scratchpad:** Initial exploratory notes on assumption-breaking testbeds (capture viewer, font lab, GOP probe, Forth REPL). |

---

## 2. Expanded Multi-Document Blueprints

While most catalog entries live as single-page seeds (`<batch>-<seq>-<slug>.md`), three projects have expanded into multi-file architecture folders:

* **[`sg1000-efi/`](./sg1000-efi/PLAN.md)** (`0-1`) — Cycle-accurate Sega SG-1000 (`z80emu` + TMS9918A VDP) emulator; drives the initial `fb-ui` / `efi-shell` extraction (`ADR 0001`), exact `16,688 µs` NTSC pacing, and USB HID boot-keyboard polling.
* **[`backplane-efi/`](./backplane-efi/README.md)** (`0-2`) — 4-state + hybrid RC/nodal digital/analog breadboard workbench (`z80emu`, `mos6502`, `ym2149-rs`, `rhai`); drives `Canvas` clipping, full ASCII glyphs, and `DocumentStore` (`postcard`) persistence.
* **[`2-3-bios-zork-efi/`](./2-3-bios-zork-efi/README.md)** (`2-3`) — Two-stage psychological horror text adventure transitioning from native `FormBrowser2` / HII (`Stage 1`) into a custom `8×16` CP437 GOP renderer (`Stage 2`) with three-tier NVRAM persistence.

---

## 3. Curated Starting Points by Goal

* **First `fb-ui` + `efi-shell` Extraction Pressure-Tests:**
  * [`0-1-sg1000-efi.md`](./0-1-sg1000-efi.md) — Fixed `16,688 µs` cadence + held USB HID keyboard input.
  * [`0-3-debug-efi.md`](./0-3-debug-efi.md) — Forces full printable ASCII (`0x20..=0x7E`), `Canvas` sub-rects, `LineEditor`, and `GetMemoryMap` helpers.
  * [`0-2-backplane-efi.md`](./0-2-backplane-efi.md) — Exercises `alloc` + `DocumentStore` over `SimpleFileSystem`.
* **Best Real-Hardware Showcases (`HP Z640` + `Quadro K2200`):**
  * [`1-3-efi-march-rs.md`](./1-3-efi-march-rs.md) — Multicore 3D SDF raymarcher across physical Xeon cores via `EFI_MP_SERVICES_PROTOCOL`.
  * [`5-4-efi-bus-poker.md`](./5-4-efi-bus-poker.md) — Live C612 SMBus / DDR4 RDIMM SPD scanner + hardware watchdog chicken.
  * [`8-5-efi-serial-ppp-doom.md`](./8-5-efi-serial-ppp-doom.md) — Zero-NIC SLIP IPv4/ICMP stack talking over the rear DB-9 `COM1` port.
* **Wildest QEMU-Specific Firmware & Hardware Abuse:**
  * [`0-0-efi-gameshark.md`](./0-0-efi-gameshark.md) — Two-VM live physical RAM scanner & cheat freezer over `ivshmem-plain` PCI BAR 2.
  * [`6-1-mmu-pinball-efi.md`](./6-1-mmu-pinball-efi.md) — Pinball bumpers enforced by real `EFI_MEMORY_RP` page faults (`FAR_EL1` / `CR2`).
  * [`1-6-efi-tracker-rs.md`](./1-6-efi-tracker-rs.md) & [`9-1-efi-virtgpu-blitter.md`](./9-1-efi-virtgpu-blitter.md) — Bare-metal VirtIO 1.0+ PCI DMA ring drivers for `virtio-sound` and `virtio-gpu`.
