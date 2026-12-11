# UEFI Quirks

Practical traps for `efi-shell` and `sg1000-efi` on `aarch64-unknown-uefi`.

## Watchdog timer

Firmware resets the machine after roughly 5 minutes unless disabled at startup (`set_watchdog_timer(0, 0x10000, None)`). Wrap this as an explicit `efi-shell` helper and call it early.

## Boot timeout vs NVRAM

Do not mutate UEFI `Timeout` automatically inside `efi-shell`. Keep `disable_boot_timeout()` opt-in so a test binary never alters boot behavior on real hardware by surprise.

## Keyboard input vs held keys

- `SimpleTextInput` / `SimpleTextInputEx` deliver key events, not reliable held-key and key-up state.
- Use `SimpleTextInput` for the ROM picker, pause, reset, and overlay toggles.
- Use a USB HID boot-keyboard driver (`class 0x03`, `subclass 0x01`, `protocol 0x01`) for gameplay directions and buttons.
- Firmware may already bind `SimpleTextInput` to a USB keyboard handle. Decide ownership explicitly instead of assuming `UsbTablet`'s "skip handles with `Input`" rule works for keyboards.

## GOP blitting and stride

Keep `gop.blt()` as the contract. Real firmware can expose `BltOnly` modes or `pixels_per_scan_line > width`. Render into a RAM `Canvas` (`BGRX`), integer-scale into it, and blit once per frame.

## Frame pacing

NTSC SG-1000 runs at `~59.9227 Hz` (`16_688` us per frame). Pace by frame duration in microseconds, not integer FPS. Expect minor jitter; firmware timers are not hardware vsync.

## QEMU `fat:rw:` directories

`fat:rw:esp` is convenient for booting `EFI/BOOT/BOOTAA64.EFI` on `aarch64` with `-M virt -accel hvf`. Treat the directory as read-only from the guest; writing back into virtual FAT is fragile.

## Interrupts and atomics

In async USB callbacks, avoid `load` + `compare_exchange` loops that can drop an update between instructions. Prefer `swap(0, Ordering::AcqRel)` when `0` is the empty sentinel.
