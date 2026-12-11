# Upstream Shell (`efi-shell`)

Upstream context: `hackweek-2026-efi` (`#![no_std]`, `#![no_main]`, `aarch64-unknown-uefi` + `x86_64-unknown-uefi`, `unsafe_code = "deny"`, `unwrap_used = "warn"`, `std_instead_of_core = "warn"`). When split into water + reusable `efi-shell`, keep this boundary strict.

## Boundary rule

* **`efi-shell` owns:** pixels, bitmap text, pointers, keys, frame pacing, display mode switching, NVRAM preferences, optional file storage.
* **Patchbay owns:** world coordinates, camera pan, routing, simulation, module/PCB chrome, shortcuts.

## Lift as-is

* `Pixel` (`BGRX`), `UiScale`, `Canvas`, `draw_shadow_text`, `draw_pill`, `glyph::bitmap`.
* `Display`, `FrameClock`, `FrameCap`, `UsbTablet`, `keyboard::poll`, `nvram`, `guid::from_name`.
* `StackBuf<N>`, `SimCommand` / `UiCommand` / `HostCommand` split, `justfile` cross-checks, lint baseline.
* Keep `water` zero-alloc even after `sim-core` uses `alloc`.

## Friction points to fix during extraction

| Area | Current behavior | Patchbay impact |
| :--- | :--- | :--- |
| `glyph::bitmap` | Uppercases ASCII; omits `^`, `~`, `@`, `#`, `*`, `=`, `'` | Pin names, units, hex/status notation lose fidelity |
| Text measurement | `draw_pill` computes width inline from `text.len()` | Pin labels, headers, and tables need measure-before-draw |
| `Pointer` | Couples `last_abs` / `project` to `Viewport` (`VIRTUAL_WIDTH = 800`) | Panning + GOP resize should reveal more bench, not stretch it |
| Single pointer poll | `App::run` reads at most one `Option<PointerEvent>` per frame | Keep drag/cancel state (`Esc` / `RMB`) in session logic |
| Keyboard adapter | Maps keys directly to water commands | Patchbay needs navigation/editing keys (`Tab`, `Enter`, arrows, `Backspace`, `Del`, hex) |
| `Canvas` clipping | Clips only to full screen bounds | Off-edge modules and scrollable hex/trace panes need sub-rects |
| `TopBarLayout` | Hand-counted `cols` array | Drifts fast; derive hit rects from one layout pass |

## Wishlist for `efi-shell`

* `measure_text(&str, UiScale) -> (usize, usize)`
* `Canvas` clip rect
* `stroke_rect` and `draw_line` (orthogonal first; diagonal later)
* Extra glyphs: `^`, `~`, `@`, `#`, `*`, `=`, `'` (lowercase optional later)
* Raw-ish key events alongside optional shortcut helpers
* `DocumentStore` trait (`list`, `load`, `save`) backed by `uefi::fs::FileSystem`
* Keep NVRAM strictly for preferences (display mode, scroll polarity), not benches
* Keep `dirty` frame gating and keyboard-only fallback when `UsbTablet::claim()` returns `None`
