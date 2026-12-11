# glyph-virus-efi

A bare-metal (`#![no_std]`, `#![no_main]`) typography sandbox and firmware font-injection toy written in Rust that uses **`EFI_HII_FONT_PROTOCOL` & `EFI_HII_DATABASE_PROTOCOL`** to forge custom bitmap glyph packages (`EFI_HII_SIMPLE_FONT_PACKAGE`), hot-patch the firmware's global system font table at runtime, and turn standard UEFI text consoles into animated pixel-art typography.

## Concept

Underneath UEFI's `SimpleTextOutput` console sits the Human Interface Infrastructure (`HII`) Font Database, which stores `8x19` narrow and `16x19` wide glyph bitmaps (`EFI_NARROW_GLYPH` / `EFI_WIDE_GLYPH`) used to draw every character in BIOS setup menus and the UEFI Shell. `glyph-virus-efi` builds binary HII Font Packages in memory, registers them via `HiiDatabase::new_package_list` (or overrides glyphs via `HiiFont`), and gives you a live pixel-art font editor on GOP—letting you redesign ASCII glyphs, inject animated wave/glitch fonts directly into firmware, and exit back to the UEFI Shell with your cursed custom font still active across the entire system!

## Key Features

- **Binary HII Font Package Compiler (`lib.rs`):** Zero-allocation serializer that constructs valid `EFI_HII_PACKAGE_LIST_HEADER` + `EFI_HII_SIMPLE_FONT_PACKAGE_HDR` binary blobs from `8x19` glyph bitmaps.
- **Interactive GOP Pixel-Glyph Editor (`usb-tablet`):** Click/drag on a zoomed `8x19` pixel grid to draw custom letters, preview them in a live terminal test box, or apply procedural filters (`Italicize`, `Invert`, `Melt`, `Runes`) across the entire ASCII charset in one click.
- **Firmware-Wide Font Persistence (Session-Scoped):** Registers the mutated font package into the global HII Database so any subsequent UEFI app or Shell prompt renders using your custom glyphs until reboot.
- **NVRAM Custom Font Cartridge:** Saves your favorite custom glyph overrides to UEFI NVRAM so your personalized firmware typeface reloads automatically on next boot.

## Design & Architecture Notes

- **Exact HII Glyph Geometry:** UEFI `EFI_NARROW_GLYPH` expects 19 rows of 8-bit bitmaps (`[u8; 19]`) plus a `GlyphCol1` attribute byte (`22` bytes total per glyph). Model this with `#[repr(C, packed)]` and `bytemuck` in `lib.rs`.
- **Dual Preview Mode:** Render both a direct GOP preview and a live `SimpleTextOutput` box (`HiiFont::string_to_image`) so you can verify how firmware's native text renderer blits your injected glyphs.
- **Safe Restoration (`[R]`):** Keep a pristine backup of the original firmware glyph table so pressing `[R]` restores standard typography immediately.

## Acceptance Criteria

- [ ] Serializes valid `EFI_HII_SIMPLE_FONT_PACKAGE` binary packages and registers them with `EFI_HII_DATABASE_PROTOCOL`.
- [ ] Interactive `8x19` pixel editor allows editing individual ASCII characters or applying batch procedural transforms via `usb-tablet` and keyboard.
- [ ] Exiting back to the UEFI Shell (or chain-loading another `.efi` binary) visibly renders all firmware console text in the newly injected custom font.
- [ ] Custom glyph sets persist to UEFI NVRAM and reload cleanly across QEMU reboots.
- [ ] HII binary package layout, glyph transforms, and checksums pass `cargo test --lib`.
