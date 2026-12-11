# SG-1000 Memory and Port I/O

Reference notes for `sg1000-core`. Covers baseline SG-1000 carts; treat mappers and peripherals as explicit opt-ins.

## CPU memory map

| Range | Size | Mapping |
| --- | --- | --- |
| `0x0000..=0x7FFF` | 32 KB | Cartridge ROM (standard flat carts) |
| `0x8000..=0xBFFF` | 16 KB | Upper ROM on 48 KB carts, or open bus / cart RAM on variants |
| `0xC000..=0xC3FF` | 1 KB | Main work RAM |
| `0xC400..=0xFFFF` | 15 KB | Mirrors of `0xC000..=0xC3FF` (`addr & 0x03FF`) |

Validate cartridge length at load time instead of panicking on out-of-bounds reads.

## Z80 I/O ports

Z80 port decoding on SG-1000 is partial. Decode the low byte cleanly first, then tighten masks only if a game cares.

| Port | Direction | Device | Notes |
| --- | --- | --- | --- |
| `0x7E` / `0x7F` | Write | SN76489 PSG | Stub initially (accept and ignore writes) |
| `0xBE` | Read / Write | TMS9918 data | Reads/writes VRAM at current address, then increments address |
| `0xBF` | Read | TMS9918 status | Returns status byte, clears frame/collision flags, resets control latch |
| `0xBF` | Write | TMS9918 control | Two-byte command latch (VRAM address or register write) |
| `0xDC` | Read | Controller port A/B | Active-low (`0` = pressed, `1` = released) |
| `0xDD` | Read | Controller port B + misc | Active-low (`0` = pressed, `1` = released) |

## VDP control latch (`0xBF`)

Keep a boolean `latch_second: bool` and `latch_low: u8`.

1. First write stores `latch_low = value` and sets `latch_second = true`.
2. Second write clears `latch_second = false` and inspects `value >> 6`:
   - `0b00`: set `vram_addr = ((value & 0x3F) << 8) | latch_low`, pre-fetch read buffer, increment `vram_addr`.
   - `0b01`: set `vram_addr = ((value & 0x3F) << 8) | latch_low` for writes.
   - `0b10`: write register `value & 0x07` with `latch_low`.
3. Any read from `0xBF` clears `latch_second = false`.
4. Any read or write on `0xBE` clears `latch_second = false`.

## Controller bit layout (active-low)

Idle state is `0xFF`. Clear a bit when pressed.

### Port `0xDC`

| Bit | Signal |
| --- | --- |
| `0` | P1 Up |
| `1` | P1 Down |
| `2` | P1 Left |
| `3` | P1 Right |
| `4` | P1 Button 1 |
| `5` | P1 Button 2 |
| `6` | P2 Up |
| `7` | P2 Down |

### Port `0xDD`

| Bit | Signal |
| --- | --- |
| `0` | P2 Left |
| `1` | P2 Right |
| `2` | P2 Button 1 |
| `3` | P2 Button 2 |
| `4..=7` | Leave set (`1`) unless emulating extra lines |

## Interrupts

- VDP asserts maskable IRQ (`INT`) once per frame when VBlank sets status bit 7 and register 1 bit 5 (`IE`) is set.
- SG-1000 games typically use Z80 `IM 1` (`0x0038`).
- NMI is not wired to a standard gameplay button like ColecoVision.
