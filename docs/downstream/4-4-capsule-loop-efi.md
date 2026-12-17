# capsule-loop-efi

A bare-metal (`#![no_std]`, `#![no_main]`) *Outer Wilds* / *Majora's Mask* style time-loop puzzle game written in Rust that uses **`RuntimeServices::update_capsule` (`CAPSULE_FLAGS_PERSIST_ACROSS_RESET`)** to preserve megabytes of raw DRAM state across literal CPU warm reboots.

## Concept

In normal firmware, a CPU reset wipes the slate clean except for tiny NVRAM variables. However, UEFI's capsule update mechanism (`UpdateCapsule`) instructs firmware to preserve flagged physical memory pages across a `ResetType::WARM` reboot and pass them right back to the next boot via the EFI System Table! `capsule-loop-efi` abuses this enterprise BIOS-flashing feature as a game mechanic: you have a strict 60-second countdown before a reactor meltdown resets the machine, and triggering a **Manual Capsule Reset (`[T]`)** preserves a 1 MB "Memory Echo" buffer (containing your map fog-of-war, decoded passcodes, and a ghostly silhouette of your previous run's cursor path) across the reboot!

## Key Features

- **Volatile DRAM Cross-Reboot Persistence:** Allocates page-aligned memory (`EfiRuntimeServicesData` / `AllocatePages`), populates a magic-header `CapsuleHeader` + `CapsuleBlockDescriptor` scatter-gather chain, and calls `runtime::update_capsule` before triggering `ResetType::WARM`.
- **Ghost Replay & Map Memory Across Reboots:** On the next boot, scans the EFI Configuration Table for the surviving capsule GUID, recovers the previous loop's recorded input replay buffer (`[RecordedInput; 3600]`), and renders your *previous self* running alongside you in real time to help press simultaneous switches!
- **60-Second Hardware Cycle-Counter Meltdown Clock:** Driven by calibrated `CNTVCT_EL0` / `RDTSC` ticks with rising visual distortion as `t -> 0`.
- **Zero-Disk, Zero-NVRAM Loop State:** The entire multi-loop state lives purely in preserved physical RAM—a cold shutdown (`ResetType::SHUTDOWN`) truly wipes the timeline.

## Design & Architecture Notes

- **Scatter-Gather Descriptor Alignment:** `EFI_CAPSULE_BLOCK_DESCRIPTOR` arrays must contain physical addresses and end with a zeroed terminator descriptor (`Length = 0, DataBlock = 0`). Keep the capsule struct `#[repr(C, align(4096))]` and verify magic/CRC32 on recovery in case firmware did not preserve the capsule.
- **QEMU `aarch64` PSCI Reset Caveat (`ArmVirtQemu`):** On QEMU `aarch64` (`-M virt`), `ResetSystem(ResetType::WARM)` invokes a PSCI `SYSTEM_RESET`, which can cause QEMU to reinitialize guest DRAM depending on machine flags and whether `CapsuleRuntimeDxe` / PEI capsule coalescing is enabled in `ArmVirtQemu`. Verify `QueryCapsuleCapabilities` at startup: if `ArmVirtQemu` wipes guest RAM on PSCI reset, target `x86_64` (`-M q35`, where OVMF PEI explicitly coalesces `PERSIST_ACROSS_RESET` capsules across warm resets) or implement a graceful fallback notice.
- **Deterministic Core (`lib.rs`):** Keep the two-player co-op-with-your-past-self puzzle logic and input-tape playback in `#![no_std]` `lib.rs` so multi-loop puzzles are host-testable.

## Acceptance Criteria

- [ ] Queries `QueryCapsuleCapabilities`, packages world state and recorded player input tape into a valid `EFI_CAPSULE_HEADER` + block descriptor chain, and invokes `update_capsule`.
- [ ] Issuing a warm reboot (`ResetType::WARM`) recovers the surviving capsule payload from the UEFI Configuration Table on the subsequent boot.
- [ ] Renders a translucent "Time Ghost" replaying the exact movements and actions from the previous boot loop to solve cooperative switch puzzles.
- [ ] Letting the 60-second countdown hit zero without triggering a capsule reset forces an unpreserved reboot, resetting the loop counter to 1.
- [ ] Capsule framing, CRC verification, and ghost replay playback pass `cargo test --lib` with zero `unsafe` blocks.
