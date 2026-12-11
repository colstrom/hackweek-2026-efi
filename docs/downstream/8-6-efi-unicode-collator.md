# efi-unicode-collator

A bare-metal (`#![no_std]`, `#![no_main]`) **linguistic typography puzzle and Unicode stress-test toy** written in Rust powered by **UEFI's surprisingly obscure `EFI_UNICODE_COLLATION_PROTOCOL`**—exploring firmware's built-in case-folding (`StriColl`, `MetaiMatch`), fat-filename 8.3 mangling (`StrToFat`), and localization tables (`SupportedLanguages`) on GOP.

## Concept & Vibes

Why does a motherboard BIOS contain a Unicode Collation engine (`UnicodeCollation2Dxe`)? Because FAT32 requires case-insensitive filename matching and deterministic short-name (`8.3`) generation across international character sets (`en`, `fr`, `de`, `ja`, etc.). `efi-unicode-collator` turns this forgotten firmware protocol into a bizarrely tactile **Word/Glob Golf & 8.3 Filename Mangler Sandbox** on GOP: feed wild Unicode strings into firmware's native `MetaiMatch` wildcard engine and `StrToFat` converter, watch how EDK2 mangles emoji, accents, and spaces into `~1` DOS names, and solve pattern-matching riddles against firmware's own collation tables!

### Design Rules & Anti-Goals
- **Delegate to firmware:** Use `EFI_UNICODE_COLLATION_PROTOCOL` directly rather than pulling `unicode-normalization` crates into `#![no_std]`.
- **Anti-goals:** Not a full Unicode font rasterizer; render a crisp hex/codepoint inspector alongside `SimpleTextOutput` and GOP `8x8` tiles.

## Key Features

- **Interactive `StrToFat` 8.3 Name Forge:** Type or click characters on an on-screen glyph board and watch firmware's live `StrToFat` implementation transform them into legal FAT32 8.3 directory entries in real time.
- **`MetaiMatch` Wildcard Lab:** Test firmware's built-in `*`, `?`, and `[a-z]` case-insensitive collation matcher across supported UEFI language profiles (`PlatformLang`).
- **Firmware Locale Explorer:** Queries `SupportedLanguages` from `UnicodeCollation2` and displays how different language drivers alter string ordering (`StriColl`).
