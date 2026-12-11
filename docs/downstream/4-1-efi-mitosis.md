# efi-mitosis

A bare-metal (`#![no_std]`, `#![no_main]`) self-inspecting, self-mutating evolutionary art organism written in Rust that uses **`EFI_LOADED_IMAGE_PROTOCOL` and `EFI_SIMPLE_FILE_SYSTEM_PROTOCOL`** to clone its own PE32+ executable on the EFI System Partition, mutate embedded genetic parameters in its `.data` section, and chain-boot its descendants.

## Concept

Every UEFI application is a standard PE32+ binary loaded into RAM by firmware. `efi-mitosis` queries its own `LoadedImage` protocol to locate its parent filesystem and source `.efi` image, parses its own PE section headers in `#![no_std]` Rust, mutates a dedicated `#[link_section = ".dna"]` genome struct inside a freshly written child binary (`\EFI\MITOSIS\GEN_0042.EFI`), and launches the next generation via `boot::load_image` / `boot::start_image`—creating an evolutionary lineage of generative pixel creatures on disk.

## Key Features

- **Zero-Allocation PE32+ Mutator (`lib.rs`):** Parses DOS/COFF/Optional headers and section tables from a raw byte slice, locates the custom `.dna` section offset, patches mutated genome bytes, and recomputes the PE header checksum.
- **Generational Lineage & Family Tree UI:** Renders the current organism's phenotype (animated cellular automata / L-system creature) alongside a phylogenetic tree of ancestors read from sibling `.efi` files in `\EFI\MITOSIS\`.
- **Interactive Artificial Selection:** Use `usb-tablet` or keyboard keys to "Breed" (`[B]`) the current organism (spawning a mutated child `.efi` on the ESP and chain-loading it) or "Cull" (`[X]`) weak branches.
- **NVRAM Generation Counter & Hall of Fame:** Tracks total generations booted and top fitness metrics in UEFI NVRAM.

## Design & Architecture Notes

- **Dedicated Genome Section:** Place the genome struct in `#[unsafe(link_section = ".dna")]` (or locate it via a 16-byte magic sentinel in `.data`) so the PE patcher never needs brittle symbol offsets.
- **Chain-Load Depth Guard:** Because `start_image` nests stack frames if called recursively forever, either exit back to a lightweight root launcher or persist the target `BootNext` NVRAM variable and issue a clean `ResetType::WARM` reboot between generations.
- **Host Unit Testing:** Test the PE32+ section locator and binary patcher on host `cargo test --lib` against a dummy byte buffer.

## Acceptance Criteria

- [ ] Inspects its own `EFI_LOADED_IMAGE_PROTOCOL` handle on boot to read its source executable from the EFI System Partition.
- [ ] Writes a valid, mutated child `.efi` binary to `\EFI\MITOSIS\` with updated genome parameters and a valid PE checksum.
- [ ] Successfully boots into the newly spawned child binary and renders a visibly mutated organism phenotype.
- [ ] Displays a browsable lineage viewer inspecting sibling `.efi` binaries on the ESP without executing them.
- [ ] PE32+ header parser and genome mutator pass `cargo test --lib` with zero `unsafe` blocks.
