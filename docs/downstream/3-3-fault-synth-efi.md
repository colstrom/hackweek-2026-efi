# fault-synth-efi

A bare-metal (`#![no_std]`, `#![no_main]`) live-coding bytecode playground and hardware-exception visualizer written in Rust that registers **native CPU exception handlers (`EFI_DEBUG_SUPPORT_PROTOCOL` / `EFI_CPU_ARCH_PROTOCOL`)** to turn illegal instructions, divide-by-zero traps, and alignment faults into generative visuals and audio percussion.

## Concept

In normal systems programming, a CPU fault (`#DE` Divide Error, `#UD` Undefined Opcode, or ARM64 `ESR_EL1` Synchronous Exception) is a fatal crash. `fault-synth-efi` embraces the chaos: it provides a tiny on-screen 16-byte machine-code hex editor ("Bytebeat for Bare Metal") that executes user-edited instruction snippets directly on the CPU, catches every hardware exception via registered firmware exception callbacks, advances the instruction pointer past the faulting op, and renders the resulting register chaos and fault vectors onto the GOP framebuffer.

## Key Features

- **Bare-Metal Exception Catching:** Hooks synchronous CPU exceptions via `EFI_DEBUG_SUPPORT_PROTOCOL::RegisterExceptionCallback` (or `EFI_CPU_ARCH_PROTOCOL`), capturing full `EFI_SYSTEM_CONTEXT` register dumps (`RAX..R15` / `X0..X30`, `RIP`/`ELR`, `EFLAGS`/`SPSR`) on every trap.
- **Live On-Screen Hex/Instruction Sequencer:** Edit a 16-slot bytecode ring buffer via keyboard or `usb-tablet` clicks while watching a sweeping playhead execute one slot per frame (or step-by-step).
- **Register-to-Pixel & Fault-Vector Visualizer:** Maps live CPU register states into shifting geometric waveforms, while each exception type (`DIV0`, `UNDEF`, `BRK`, `ALIGN`) triggers distinct screen-wide chromatic aberration flashes and PC-speaker / serial-MIDI percussion hits.
- **Safe Recovery Trampoline:** Exception handler automatically increments `RIP`/`ELR` past the trapped instruction and zeroes volatile fault flags so the VM never hangs or triple-faults.

## Design & Architecture Notes

- **Architecture-Specific Sandboxing:** Keep the executable scratch page tiny (one 4 KB page allocated via `AllocatePages` with `EfiLoaderCode`), pre-filled with `NOP` / `RET` sleds, and restrict executed snippets to register-only ALU + deliberate trap instructions (`ud2`/`div` on `x86_64`, `brk`/`udf` on `aarch64`) so memory pointers aren't corrupted.
- **Fallback Interpreter Mode:** Include a deterministic software CPU emulator in `lib.rs` for host unit tests (`cargo test --lib`) and as a safe fallback if a specific UEFI build restricts `DebugSupport` vector registration.
- **NVRAM Preset Cartridges:** Save favorite glitch-art bytecode patches to UEFI NVRAM.

## Acceptance Criteria

- [ ] Registers native CPU exception handlers in UEFI and survives deliberate divide-by-zero and undefined-instruction traps without rebooting.
- [ ] Displays live post-trap register values (`X0..X7` / `RAX..RDI`) and exception syndrome codes in real time on the GOP display.
- [ ] Interactive bytecode grid lets the user toggle trap instructions and ALU ops on the fly, visibly mutating the generative waveform.
- [ ] Resetting (`[R]`) restores a clean, non-faulting baseline loop immediately.
- [ ] Core bytecode sequencer, register-to-color mapping, and software fallback VM pass `cargo test --lib`.


