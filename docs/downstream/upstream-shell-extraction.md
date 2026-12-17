# Upstream Shell Extraction Blueprint (`fb-ui` + `efi-shell`)

> *Following Rule 3 ("Discover Abstractions, Never Invent Them Early"): mapping the proven seams from `hackweek-2026-efi` against the full 36-project downstream UEFI catalog.*

---

## Target Workspace Split

Split shared infrastructure into two strictly layered `#![no_std]` crates:

```text
workspace/
├── fb-ui/          # Zero-alloc, pure-Rust (#![no_std], #![deny(unsafe_code)]) 2D framebuffer UI & primitives
├── efi-shell/      # Bare-metal UEFI hardware, protocol, DMA, storage & async-event adapters
└── apps/
    ├── hackweek-2026-efi/
    ├── backplane-efi/
    └── ...
```

---

## 1. `fb-ui` (Platform-Agnostic Framebuffer UI & Primitives)

Everything in `fb-ui` compiles on `aarch64-unknown-uefi`, `x86_64-unknown-uefi`, `wasm32-unknown-unknown`, and host test targets with **zero heap allocation** and **zero `unsafe` blocks**.

### Proven Core (Carved Directly from `hackweek-2026-efi`)
* **`geom`:** `ScreenSize` (`NonZeroUsize`), `ScreenPos`, `VirtualPos`, `VirtualDelta`, `Rect`, and aspect-preserving `Viewport`.
* **`gfx`:** `BGRX` `Pixel` (`bytemuck::Pod`), discrete `UiScale` (`X2` / `X3` / `X4`), `Canvas<'a>` (`fill_rect`, `dim_rect`, `draw_glyph`).
* **`text`:** `StackBuf<N>` (`core::fmt::Write`) and `8x8` bitmap glyph blitter with drop-shadow rendering.
* **`input`:** `Buttons` (`bitflags`), `TabletAxis` (`BoundedU16<0, 32767>`), `PointerEvent`, `Pointer` edge/wheel tracker, and `LightSwitch` / `FrameTelemetry`.
* **`hud`:** Single-source-of-truth `TopBarLayout` badge hit-testing, `draw_pill`, centered modal overlay frame, and resolution-scaled cursor sprites (`Arrow`, `OpenHand`, `ClosedHand`).

### High-Leverage Convergence Note (`Canvas` Stride + Full ASCII)

Across the catalog (`debug-efi`, `backplane-efi`, `acpi-xray-efi`, `efi-disk-carver`, `efi-ether-forge`, `efi-regex-golf`, `bios-zork-efi`), **seven distinct concepts independently hit the exact same four limits** in `src/gfx.rs` and `src/hud/glyph.rs`:

1. **`Canvas` `stride` + `sub_canvas(Rect)`:** Adding a `stride: usize` (row pitch in pixels) alongside `Rect` bounds lets `canvas.sub_canvas(rect)` return a borrowed child `Canvas<'_>` with a local `(0, 0)` origin and automatic edge clipping—zero allocation, zero coordinate offset math inside panes, tree views, or hex inspectors.
2. **Full Printable ASCII (`0x20..=0x7E`):** Expanding `glyph.rs` to cover lowercase plus `^`, `~`, `@`, `#`, `*`, `=`, `'`, `\`, `;`, `"`, `{`, `}`, `&`, `$` unblocks assembly syntax, pin labels, and regex patterns simultaneously.
3. **Pre-Draw Text Measurement (`measure_text`):** Separating `(cols * GLYPH_W * scale, GLYPH_H * scale)` from `draw_pill` lets tables, carets, and scrollable panes compute bounds before rendering.
4. **Zero-Alloc `LineEditor` & `LogRing<COLS, ROWS>`:** Pairing a cursor-aware `[u8; N]` line buffer (`Backspace`, `Left`/`Right`, `Home`/`End`, history) with `[StackBuf<COLS>; ROWS]` gives any REPL, BIOS setup screen, or monitor a drop-in terminal widget.

### Downstream Pressure-Test Extensions (Add as Needed)

| Extension | Driven By Downstream Projects | Design Notes |
| :--- | :--- | :--- |
| **Full Printable ASCII (`0x20..=0x7E`) + `StackBuf16`** | `backplane-efi`, `efi-regex-golf`, `bios-zork-efi`, `efi-unicode-collator` | Add `^`, `~`, `@`, `#`, `*`, `=`, `'`, `\`, `;`, quotes, and a fixed `[u16; N]` UCS-2 writer for UEFI text/regex/collation protocols |
| **`Canvas` Sub-Rect Clipping (`sub_canvas(Rect)`)** | `acpi-xray-efi`, `backplane-efi`, `efi-ether-forge`, `efi-disk-carver` | Bounds-clamped drawing window with local `(0, 0)` origin for scrollable tree views, split panes, and hex inspectors |
| **Vector & Shape Blitters (`stroke_rect`, `draw_line`, `draw_circle`)** | `backplane-efi`, `mmu-pinball-efi`, `efi-tls-orrery`, `nvme-polygraph-efi`, `efi-boot-roulette` | Integer Bresenham lines (orthogonal Manhattan traces + polygraph waveforms), midpoint circles/rings, and rotated sector spokes |
| **Graph, Treemap & Flamegraph Renderers** | `efi-driver-hijack`, `backplane-efi`, `efivar-git-log`, `efi-fpdt-archaeologist` | Reusable node-and-edge layout/blitter, spatial memory-map treemaps, and horizontal stacked timeline spans + `ProfileScope` |
| **Interactive Widgets (`Slider`, `Keypad`, `TextInput`, `TreeRow`, `HexView`)** | `efi-numbers-station`, `efi-launch-key`, `efi-regex-golf`, `acpi-xray-efi`, `efi-disk-carver` | Stateless layout + hit-test structs mirroring `TopBarLayout` so rendering and pointer hit-testing never drift |
| **Tile Dirty-Tracking & RLE Frame Blitter** | `efi-vnc-parasite`, `efi-pxe-cast`, `sg1000-efi` | `32x32` dirty-tile `[u64; 64]` bitmask tracker + zero-alloc RLE sprite/frame decompressor into `Canvas<'a>` |

## 2. `efi-shell` (Bare-Metal UEFI Hardware & Protocol Shell)

`efi-shell` isolates all `unsafe` FFI/asm blocks behind narrow, audited boundaries (`undocumented_unsafe_blocks = "warn"`).

### Proven Core (Carved Directly from `hackweek-2026-efi`)
* **`clock`:** `FrameClock` (`CNTVCT_EL0` on `aarch64`, `RDTSC` + `boot::stall` calibration on `x86_64`) and `FrameCap` (`30 / 60 / 120 / 240 / Uncapped` + exact microsecond period mode for `16,688 µs` NTSC pacing).
* **`display`:** `Display` over `GraphicsOutput` (`GOP`) with mode deduplication, NVRAM resolution restore/save, and `BltOp::BufferToVideo` present.
* **`nvram` & `guid`:** Compile-time RFC-9562 `UUIDv8` vendor GUID derivation (`guid::from_name`) and typed `bytemuck::Pod` NVRAM variable helpers.
* **`usb_hid`:** Lock-free `AtomicU64` mailbox async interrupt driver for `usb-tablet` (`0x03/0x00/0x00`) alongside `SimpleTextInput` (`keyboard::poll`).

### High-Leverage Convergence Note (`PinnedToken<T>` + `DmaSlice<ALIGN>`)

Two narrow primitives eliminate ~80% of the `unsafe` boilerplate across the storage, networking, and hardware-probing entries in the catalog:

1. **`PinnedToken<T>` / `AsyncSlot<T>`:** At least eight projects (`efi-net-arcade`, `efi-numbers-station`, `efi-tls-orrery`, `efi-redfish-pong`, `efi-vnc-parasite`, `efi-disk-carver`, `acpi-theremin-efi`, `efi-ether-forge`) rely on non-blocking UEFI `EFI_EVENT` completion tokens (`CreateEvent` + `CheckEvent`). Encapsulating the pinned event + status/payload slot in one `efi-shell` type prevents self-referential move bugs and guarantees `CloseEvent` on `Drop`.
2. **`DmaSlice<const ALIGN: usize>`:** Misaligned transfer buffers are the #1 source of `EFI_INVALID_PARAMETER` on `aarch64` across `BlockIo` (`sector-crawler-efi`), `ExtScsiPassThru` (`efi-tape-deck`), `NvmExpressPassThru` (`nvme-polygraph-efi`), and VirtIO (`efi-tracker-rs`, `efi-virtgpu-blitter`). A single `#[repr(C, align(4096))]` wrapper type in `efi-shell` enforces `media.io_align` / page alignment at compile time.

### Downstream Pressure-Test Extensions (Add as Needed)

| Extension | Driven By Downstream Projects | Design Notes |
| :--- | :--- | :--- |
| **USB Boot-Keyboard HID Driver (`0x03/0x01/0x01`) & `SimpleTextInputEx`** | `sg1000-efi`, `boot-ware-efi`, `acpi-theremin-efi` | Held-key D-pad/action state via `AtomicU64::swap(0, Ordering::AcqRel)` plus key-up/down notifications and keyboard lock LED control |
| **`DocumentStore` & `DevicePath` Codec** | `backplane-efi`, `sg1000-efi`, `seal-of-quality-efi`, `sector-crawler-efi`, `efi-boot-roulette` | Bounded ESP file read/write (`SimpleFileSystem`), TLV `DevicePath` decoder/encoder, and `EFI_LOAD_OPTION` + `BootNext` helpers |
| **`DmaSlice<const ALIGN: usize>` & VirtIO PCI Cap Walker** | `sector-crawler-efi`, `efi-tape-deck`, `nvme-polygraph-efi`, `efi-tracker-rs`, `efi-virtgpu-blitter` | `#[repr(C, align(4096))]` aligned buffers (`media.io_align` / `PciIo::map`) + reusable VirtIO 1.0+ `PCI_CAP_ID_VNDR` queue setup |
| **Non-Blocking `PinnedToken<T>` & `EVT_TIMER` Helpers** | `efi-net-arcade`, `efi-numbers-station`, `efi-tls-orrery`, `efi-redfish-pong`, `efi-vnc-parasite`, `acpi-theremin-efi` | Safe `Pin<Box<...>>` wrappers around `BootServices::create_event` / `check_event` / `set_timer` for zero-stall async I/O |
| **Page Permissions (`MemoryAttributeProtocol`)** | `mmu-pinball-efi`, `debug-efi` | Safe `set_memory_attributes` / `clear_memory_attributes` RAII guards (`EFI_MEMORY_RP` / `EFI_MEMORY_XP`) that automatically restore page attributes on `Drop` |
| **Firmware Introspection (`HandleDatabase`, `AcpiTables`, `MemoryMap`, `FPDT`)** | `efi-driver-hijack`, `silicon-terrarium-efi`, `acpi-xray-efi`, `efivar-git-log`, `efi-fpdt-archaeologist` | Safe, checksum-verified ACPI SDT table walkers, `GetMemoryMap` snapshot helpers, and handle/protocol GUID enumerators |
| **Transient GOP, Protocol Hook & Watchdog Lifecycle** | `shell-rpg-efi`, `melt-efi`, `efi-vnc-parasite`, `efi-virtgpu-blitter`, `efi-bus-poker` | Clean `Drop` release/rebind of exclusive `GOP` / `PciIo` handles around `LoadImage`/`StartImage`, `GOP->Blt` interceptors, and explicit watchdog disarming |
