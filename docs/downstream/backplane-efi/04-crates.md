# Crates

## Selected (integration order)

| Order | Crate | Role | Notes |
| :---: | :--- | :--- | :--- |
| 1 | `bitflags` | Pin flags, control signals, modifiers | Already in stack; `no_std` |
| 2 | `bounded-integer` | Bit widths, dividers, quotas | Already in stack; `no_std` |
| 3 | `thiserror` | Core / codec / store errors | Already in stack; `default-features = false` |
| 4 | `serde` | DTO serialization | `default-features = false, features = ["derive", "alloc"]` |
| 5 | `postcard` | Compact binary saves & ROM bundles | `default-features = false, features = ["alloc"]` |
| 6 | `monostate` | Type-level header/version guards (`MustBe!`) | Optional if `BenchEnvelope` is enough; verify UEFI check |
| 7 | `hashbrown` | ID/name lookup maps | Replaces `std::collections::HashMap` |
| 8 | `z80emu` | First CPU module | Honest `no_std`, chip revisions, execution-path debug hooks |
| 9 | `ym2149-rs` | First peripheral chip | External clock, register latches, chip select |
| 10 | `mos6502` | Second CPU family | Proves `sim-core` is not Z80-shaped |
| 11 | `rhai` | Pin-bound script card + repinner | `default-features = false, features = ["no_std"]` + `alloc` |

Gate CI on `cargo check` for host + `aarch64-unknown-uefi` + `x86_64-unknown-uefi` from commit 1 so transitive `std` never sneaks in.

## Considered and ruled out

| Crate | Reason ruled out |
| :--- | :--- |
| `mlua` | Wraps C Lua/Luau (`libc` / `setjmp` / C build glue); wrong fight on `*-unknown-uefi` |
| `rz80` | Bundles Z80 + PIO + CTC + daisychaining; solves the wiring game for you |
| `devices6502` | Solves address decoding in Rust instead of on the patchbay |
| `m68k` | Strong core, wrong first CPU: 16/32-bit bus + prefetch adds noise too early |
| `r68k` | Musashi port semantics over clean module boundaries |
| `egui` / `iced` | Wrong layer for bare-metal GOP; keep desktop thin if added |
| Custom bytecode VM | Fun trap; defer unless `rhai` hits a real wall |
