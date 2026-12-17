# efi-pe-quine-theater

A bare-metal (`#![no_std]`, `#![no_main]`) **live binary self-disassembler and memory-segment theater** written in Rust that reads its **own running machine code directly from RAM via `EFI_LOADED_IMAGE_PROTOCOL` (`ImageBase` / `ImageSize`)**, decodes its own `aarch64` or `x86_64` instructions in real time, and renders a live "Matrix / Cyberpunk" map of its own `.text`, `.rodata`, and `.data` sections executing on GOP.

## Concept & Vibes

When UEFI loads your `.efi` binary, `EFI_LOADED_IMAGE_PROTOCOL` hands you the exact physical start address (`ImageBase`) and byte length (`ImageSize`) of your own executable in RAM. `efi-pe-quine-theater` turns inward: it parses its own in-memory PE32+ section headers, computes live Shannon entropy and instruction histograms over its own `.text` code bytes, plots a real-time hilbert/raster map of every byte of itself in memory (highlighting the instruction pointer neighborhood of the render loop itself!), and lets you inspect your own compiled Rust functions live on bare metal.

### Design Rules & Anti-Goals
- **Read-only self-introspection:** Inspect `ImageBase..ImageBase + ImageSize` strictly read-only (`core::slice::from_raw_parts`)—never self-modify executable code pages (which are enforced `RO + X` on `edk2-stable202608` via `ImageProtectionPolicy`).
- **Section-bounded reads:** Walk parsed PE section headers (`VirtualAddress`..`VirtualAddress + VirtualSize`) rather than blindly sweeping unaligned gaps between sections in case `DxeCore` unmaps guard pages between `W^X` segments.
- **Anti-goals:** Not a full symbol-demangling DWARF debugger; focus on PE32+ section anatomy, `aarch64` fixed-32-bit opcode classification (`BL`, `LDR`, `STR`, `ADD`, `B.cond`, `MRS`), and visual byte-entropy mapping.

## Key Features

- **Live In-Memory PE32+ Anatomy Viewer:** Parses DOS/COFF/Optional headers directly from `LoadedImage::info()` in RAM, mapping `.text`, `.rodata`, `.data`, and `.reloc` virtual ranges onto an interactive GOP memory bar.
- **Architectural Opcode Classifier (`aarch64` / `x86_64`):** Decodes raw instruction words from `.text` into instruction families (Branches, Loads/Stores, ALU, System/SIMD) and renders a color-coded "DNA spectrogram" of the compiled binary.
- **Self-Checksum & Integrity Pulse:** Continuously hashes its own read-only `.text` + `.rodata` pages with `FrameClock` telemetry to prove zero bit-rot in DRAM while running.
