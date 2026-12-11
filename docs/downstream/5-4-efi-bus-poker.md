# efi-bus-poker

A bare-metal (`#![no_std]`, `#![no_main]`) low-level motherboard telemetry and hardware-timer playground written in Rust that probes **`EFI_SMBUS_HC_PROTOCOL` (System Management Bus / I2C)**, **ACPI Power Management (`PMTimer`)**, and **`BootServices::set_watchdog_timer`** to visualize raw I2C bus topology and play "Dead Man's Switch" chicken with the hardware watchdog.

## Concept

On real motherboards (and QEMU's `q35` ICH9 SMBus controller), `EFI_SMBUS_HC_PROTOCOL` talks directly to SPD RAM EEPROMs, thermal sensors, and clock generators over a 2-wire I2C bus—while UEFI's hardware Watchdog Timer silently counts down to force a system reset if boot hangs. `efi-bus-poker` turns these low-level board management primitives into an interactive hardware cockpit: scan the SMBus address space (`0x00..=0x7F`) to map responding I2C devices and decode virtual DDR SPD bytes, and play a high-stakes "Watchdog Defusal" mini-game where you have to keep feeding (`set_watchdog_timer`) an armed hardware reset timer while solving bus-address puzzles.

## Key Features

- **SMBus / I2C Address Space Scanner:** Sweeps slave addresses (`0x00..=0x7F`) using `EfiSmbusHcProtocol::execute` (`EfiSmbusQuickRead` / `EfiSmbusReadByte`), mapping active devices on a visual 16x8 bus matrix and dumping raw SPD/sensor register pages.
- **Hardware Watchdog "Dead Man's Switch" Mode (`[W]`):** Arms UEFI's real firmware watchdog (`BootServices::set_watchdog_timer(10, ...)`) with a dramatic on-screen countdown bar; solve incoming bus-parity challenges to pet the watchdog before firmware forcibly reboots the VM.
- **Architectural Timer Drift & Jitter Scope:** Compares `CNTVCT_EL0`/`RDTSC` against UEFI `stall()` / ACPI PM timer ticks to graph real-time hypervisor scheduling jitter as an oscilloscope trace on GOP.
- **NVRAM Bus Baseline Diff:** Saves a snapshot of discovered SMBus/PCI registers to NVRAM and highlights any hardware state differences on subsequent boots.

## Design & Architecture Notes

- **Cross-Architecture Graceful Degradation:** On QEMU `x86_64` (`-M q35`), ICH9 SMBus (`8086:2930`) is present on the PCI bus; on `aarch64` (`-M virt`), if `EFI_SMBUS_HC_PROTOCOL` is absent, automatically fall back to scanning PCI Configuration Space (`EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL`) and PL031 RTC / GIC distributor registers so both architectures get rich live hardware registers to poke.
- **Safe Watchdog Disarming:** Always call `boot::set_watchdog_timer(0, 0x10000, None)` on normal exit (`[Q]` / `Esc`) so quitting the app doesn't unexpectedly reboot the VM 10 seconds later!
- **Host Unit Testing:** Keep SPD byte decoders, jitter graph math, and watchdog puzzle generators inside `#![no_std]` `lib.rs`.

## Acceptance Criteria

- [ ] Probes `EFI_SMBUS_HC_PROTOCOL` (and/or `EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL`) to build a live 16x8 address map of responding hardware devices.
- [ ] Clicking any active bus node with `usb-tablet` dumps and decodes its raw register/SPD bytes in an interactive inspector pane.
- [ ] Arming Watchdog Mode engages `BootServices::set_watchdog_timer` and visibly resets the VM if the player fails to pet the timer before `t = 0`, while cleanly disarming on `[Q]` exit.
- [ ] Renders a real-time hypervisor/CPU timer jitter oscilloscope at 60 FPS on GOP.
- [ ] SPD/register decoders and jitter statistics pass `cargo test --lib` with zero `unsafe` blocks.
