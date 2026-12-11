# efi-gameshark

A bare-metal (`#![no_std]`, `#![no_main]`) multi-VM hardware probe, live memory scanner, and GameShark / Action-Replay cartridge written in Rust that runs inside **UEFI firmware** on one QEMU VM to inspect, freeze, and hijack the live physical memory of a **second bare-metal UEFI VM** over PCI shared memory (`ivshmem-plain`).

## Concept

Classic console cheat cartridges (GameShark, Action Replay, Pro Action Replay) sat physically between the cartridge slot and the CPU bus—snooping reads/writes, freezing RAM addresses mid-frame, and injecting jump vectors. `efi-gameshark` recreates that hardware-probe experience across two QEMU virtual machines. By mapping a shared `ivshmem-plain` PCI BAR (`1AF4:1110`) into both guests, the **Probe VM** gets raw, zero-latency physical memory access to the **Target VM's** state arena—allowing live value hunting, address freezing, visual memory-activity heatmaps, and JTAG-style remote procedure triggers while both machines run bare-metal without an OS.

## Key Features

- **Bare-Metal `ivshmem-plain` PCI Bus Mapper:** Discovers the Inter-VM Shared Memory PCI controller via `EFI_PCI_IO_PROTOCOL`, reads BAR 2 physical base/size, and maps the shared aperture directly into the Probe VM's address space.
- **Live 2D Memory Activity Heatmap:** Diffs the target VM's shared RAM against a shadow snapshot every frame, rendering a real-time spatial pixel map where hot/mutating structs glow bright cyan/amber and static regions stay dark—letting you *visually spot* variables changing as you interact with the target VM.
- **GameShark / Action-Replay Value Scanner & Freezer:**
  - *Progressive Narrowing Filter:* Scan for `u8`/`u16`/`u32`/`i32` values using `Exact Value`, `Increased`, `Decreased`, `Changed`, or `Unchanged` passes across frames.
  - *Active Cheat Code Engine:* Enter classic `80XXXXXX YYYY` (continuous write/freeze) or `D0XXXXXX YYYY` (conditional trigger) codes that overwrite target memory every `FrameClock` tick.
- **JTAG Function-Trigger Mailbox (`POKE-RPC`):** Discovers a magic-header JTAG control block in shared RAM to trigger registered target functions remotely (e.g., `SpawnShockwave`, `ToggleRave`, `DumpRegisters`, `ResetWorld`) with user-supplied arguments—or flip raw feature flags live.
- **Two-VM Lockstep Split Workflow:** Run both VMs side-by-side on macOS (`just run-target` and `just run-probe`), interacting with the Target VM while watching its internal organs twitch on the Probe VM.

## Design & Architecture Notes

- **QEMU `ivshmem-plain` Wiring:** Both `just` targets share a host-backed POSIX/file memory object:
  ```sh
  -object memory-backend-file,size=16M,share=on,mem-path=/tmp/efi-jtag-bus.bin,id=bus \
  -device ivshmem-plain,memdev=bus
  ```
- **Target Integration Tiers:**
  - *Tier 1 (Zero-Instrumentation Snooping):* Any target UEFI app that places its `Session` state (or custom allocator arena) inside BAR 2 is immediately inspectable and hackable without knowing struct layouts in advance.
  - *Tier 2 (JTAG Tap Header):* A small `#![no_std]` `jtag-tap` trait lets a target expose named function slots (`[&str; 8]`) and a ring-buffer command word so the Probe VM can invoke target callbacks cleanly on the target's own main loop.
- **Safe Volatile Memory Access (`lib.rs`):** Wrap the raw BAR 2 pointer behind a safe `BusWindow` abstraction using `core::ptr::read_volatile` / `write_volatile` with strict bounds checks so out-of-range pokes or unaligned reads never trigger alignment faults on `aarch64`.
- **NVRAM Cheat Cartridges:** Persist discovered cheat code lists per target magic ID in UEFI NVRAM so your favorite "GameShark codes" survive VM restarts.

## Acceptance Criteria

- [ ] Both `Target` and `Probe` QEMU instances boot on `aarch64` (HVF) and `x86_64` (TCG) and map the shared `ivshmem-plain` PCI BAR 2 window.
- [ ] Live memory heatmap visibly highlights changing regions in real time when state mutates inside the Target VM.
- [ ] Progressive value scanner (`Exact` -> `Changed` / `Decreased`) narrows down a target variable (such as seed count, wave speed, or player health) to its exact offset within 3–4 passes.
- [ ] Activating a GameShark freeze code (`80XXXXXX YYYY`) locks the value in the Target VM even while the Target tries to overwrite it every frame.
- [ ] Triggering a JTAG remote function slot from the Probe VM executes the corresponding action inside the Target VM on the very next tick.
- [ ] Scanner filter engine, cheat-code VM (`80`/`D0` opcodes), and shadow-diff heatmap pass `cargo test --lib` with zero `unsafe` blocks.
