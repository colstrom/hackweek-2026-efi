# debug-efi

A bare-metal (`#![no_std]`, `#![no_main]`) **interactive MS-DOS `DEBUG.COM`-style machine monitor, live disassembler, and hardware probe** written in Rust that runs directly inside **UEFI firmware**—combining **`EFI_GRAPHICS_OUTPUT_PROTOCOL`**, **`EFI_SERIAL_IO_PROTOCOL`**, and **`EFI_DEBUG_SUPPORT_PROTOCOL`** on `aarch64` and `x86_64` before an operating system ever boots.

## Concept & Vibes

In 1981, Tim Paterson wrote `DEBUG.COM` for 86-DOS so engineers could sit directly on top of bare hardware with a terse `-` prompt: dumping raw RAM (`D`), patching bytes (`E`), disassembling machine code (`U`), poking I/O ports (`I`/`O`), and single-stepping instructions (`T`) without an IDE or source map getting in the way. Modern UEFI firmware is an entire miniature operating system hiding behind a sterile vendor logo—yet once an OS boots, virtual memory, kernel isolation, and hypervisors lock you out of touching raw physical memory and firmware tables directly.

`debug-efi` brings that unapologetic 1980s monitor ethos into 64-bit UEFI—and upgrades it with modern visual ergonomics. Booting drops you straight into a high-contrast CRT-crisp GOP terminal (mirrored simultaneously over QEMU's `-serial stdio` UART) with a blinking `-` prompt. You can type classic single-letter hex commands (`D`, `E`, `U`, `R`, `S`, `F`, `C`, `L`, `W`) or use your `usb-tablet` pointer to click directly on hex addresses, follow live pointers like hyperlinks, and inspect a visual map of physical RAM.

### Design Rules & Anti-Goals
- **Terse, tactile immediacy:** Classic single-letter hexadecimal command grammar (`d 1000 l40`, `u rip`, `e addr 90 90`) where every keystroke feels like talking straight to the CPU.
- **Safety rails without losing power:** Validate target physical addresses against UEFI's live `GetMemoryMap` before reading/writing so an accidental `d 0` prints `UNMAPPED` instead of hanging the VM, while keeping an explicit `FORCE` override (`d!`) for intentional hardware poking.
- **Anti-goals:** Not a source-level DWARF/PDB debugger, not a full POSIX shell, and not a heavy multi-window TUI framework; keep the screen focused on a crisp primary terminal pane plus an optional collapsible register/memory-map side rail.

## Key Features

- **Classic `DEBUG` Command Engine (`lib.rs`, `#![no_std]`):**
  - *Memory & Math:* `D` (hex + ASCII dump with clickable pointer highlighting), `E` (enter bytes/ASCII), `F` (fill), `M` (move/copy), `C` (compare), `S` (search byte/string patterns), and `H` (hex arithmetic `H a b` -> `a+b  a-b`).
  - *Disassembly & Scratchpad (`U` & `A`):* Disassembles 64-bit instructions (`iced-x86` with `default-features = false` on `x86_64`; a compact `#![no_std]` 32-bit instruction decoder on `aarch64`) and provides a safe `EfiLoaderCode` scratch page (`A`) for assembling/testing tiny instruction sequences.
  - *Registers & Single-Step (`R`, `T`, `P`, `G`):* Hooks synchronous debug/breakpoint exceptions via `EFI_DEBUG_SUPPORT_PROTOCOL` (or native vector handlers) to inspect `RAX..R15` / `X0..X30`, `RIP`/`ELR`, and flags, single-stepping (`T`) or running to breakpoints (`G`) inside allocated scratch code.
- **Visual `GetMemoryMap` Cartography & Click-to-Dump (`usb-tablet`):** Press `Tab` (or click `[MAP]`) to toggle a spatial bar/treemap of physical RAM (`EfiConventionalMemory`, `EfiBootServicesCode`, `EfiACPIMemoryNVS`, `MMIO`); clicking any region immediately dumps or disassembles its base address.
- **Raw Disk, File & Hardware Bus I/O (`L`, `W`, `N`, `I`, `O`):**
  - Load/save scratch buffers to `/DEBUG/` files on the ESP (`SimpleFileSystem`) or read raw sectors from `EFI_BLOCK_IO_PROTOCOL` handles (with write-interlock safety on boot media).
  - Read/write hardware MMIO registers and legacy `x86_64` I/O ports (`I` / `O`) via `EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL`.
- **Dual GOP + Serial UART Console & NVRAM Bookmarks:** Renders at 60 FPS on GOP via `Canvas<'a>` while mirroring I/O to `EFI_SERIAL_IO_PROTOCOL` (so you can paste hex scripts from macOS Terminal!), and persists named address bookmarks (`$scratch`, `$gop`, `$rsdp`) and color themes in UEFI NVRAM.

## Design & Architecture Notes

- **QEMU Hardware & Flags:** Works out of the box with your existing `justfile` (`-serial stdio`, `virtio-gpu-pci`, `qemu-xhci`, `usb-kbd`, `usb-tablet` on both `aarch64` HVF and `x86_64`), plus an optional secondary scratch disk (`-drive if=none,id=scratch,format=raw,file=target/dist/scratch.img -device virtio-blk-pci,drive=scratch`) for safe raw sector `L`/`W` testing.
- **Firmware Traps & Edge Cases (`edk2-stable202608`):**
  - *Strict `W^X` Image & Page Permissions:* Modern EDK2 (`edk2-stable202502`+) enforces strict `W^X` (`ImageProtectionPolicy`) on both `aarch64` (`ArmVirtQemu`) and `x86_64`: `EfiBootServicesData` is marked non-executable (`XP`) and `EfiBootServicesCode` / `EfiLoaderCode` pages are often mapped `RO` or `XP` after allocation. Allocating `MemoryType::LOADER_CODE` alone is no longer sufficient to make a page writable *and* executable—explicitly call `EFI_MEMORY_ATTRIBUTE_PROTOCOL::clear_memory_attributes(addr, 4096, EFI_MEMORY_XP | EFI_MEMORY_RO)` (and restore `EFI_MEMORY_XP` on cleanup) so `A`, `G`, and `T` never trigger unexpected NX faults.
  - *`GetMemoryMap` Freshness:* Cache the memory map on boot and refresh it on demand (`[M]` or `map` command) so `D` bounds-checking stays fast and accurate without allocating every frame.
  - *Restoring Exception Vectors:* Always unregister `EFI_DEBUG_SUPPORT_PROTOCOL` callbacks on exit (`Q`) so firmware remains clean on shutdown or chain-boot.
- **Upstream Shell Pressure-Test (`fb-ui` & `efi-shell`):**
  - **`fb-ui`:** Directly forces full printable ASCII (`0x20..=0x7E`) in `glyph.rs`, `measure_text`, `Canvas` sub-rect clipping (`sub_canvas(Rect)` for split terminal + register rail), scrolling text ring buffers, and line-input cursor editing.
  - **`efi-shell`:** Exercises `GetMemoryMap` snapshot helpers, `PciRootBridgeIo` safe peeks, `SimpleSerialIo` non-blocking polling, and `EFI_DEBUG_SUPPORT_PROTOCOL` exception registration—reusable across `efivar-git-log`, `fault-synth-efi`, `mmu-pinball-efi`, and `efi-pe-quine-theater`.

## Acceptance Criteria

- [ ] Boots on both `aarch64` (HVF) and `x86_64` (TCG) into a responsive `-` monitor prompt rendered on GOP and mirrored over `-serial stdio`.
- [ ] `D`, `E`, `F`, `M`, `C`, `S`, and `H` execute accurately on memory ranges, rejecting unmapped addresses cleanly via `GetMemoryMap` unless `d!` override is used.
- [ ] `U` disassembles live code pages (including its own `LoadedImage` `.text` segment) on both `x86_64` and `aarch64`, and clicking any highlighted pointer in GOP jumps straight to that address.
- [ ] Scratchpad `A` / `T` / `G` executes small register-ALU instruction sequences in an `EfiLoaderCode` page (with `EFI_MEMORY_ATTRIBUTE_PROTOCOL` `W^X` permissions cleared), single-stepping (`T`) and printing full CPU register states without wedging firmware.
- [ ] Command lexer, expression evaluator (`addr + offset * scale`), hex/ASCII formatter, and `GetMemoryMap` range validator pass `cargo test --lib` with `#![deny(unsafe_code)]`.
