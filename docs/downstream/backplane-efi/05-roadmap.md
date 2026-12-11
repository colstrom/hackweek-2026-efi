# Roadmap

## Workspace shape

1. `sim-core` (`#![no_std]` + `alloc`): `Logic`, nets, modules, flattening, versioned `postcard` DTOs, scripting.
2. `bench-app` (`#![no_std]` + `alloc`): camera, routing, probing, breadboard/PCB UX, renders via `efi-shell`.
3. `bench-uefi` (`#![no_std]`, `#![no_main]`): `efi_main`, `DocumentStore` over `uefi::fs::FileSystem`, optional host bridges.
4. `bench-desktop` (optional): fast iteration, host dump/inspect CLI reusing `BenchEnvelope` + `Debug`.

## Phases

| Phase | Scope | Exit check |
| :--- | :--- | :--- |
| **0. Skeleton** | Workspace + CI checks across host and both UEFI targets | Clean `cargo check` on all three targets |
| **1. Dumb bench** | Pan camera, place parts, L/Z auto-route, manual elbows, keyboard pin cursor | Switch -> net -> LED works; two switches trigger `Conflict` |
| **2. First silicon** | Clock (step + Hz), `include_bytes!` hex ROM, RAM, hex/LED bar, `z80emu` | Reset -> fetch -> blinkenlight; single-step shows bus state |
| **3. Diagnostics & saves** | Net transition history, driver attribution, `DocumentStore` + `BenchEnvelope` | Spot a bus-fight culprit fast; save/reload round-trips cleanly |
| **4. Nesting & fab** | Local `defs`, flattening with provenance, breadcrumbs, `PinContract`, resolder, lossless salvage | Build glue logic once, fab 2+ copies, resolder compatible swap |
| **5. Second chip** | `ym2149-rs` behind chip select + clock divider | Bus writes mutate observable chip state |
| **6. `rhai` & repinner** | Pin-bound script card + power meter; manual + `rhai` repinner ECO | Script cannot read unpatched nets or hang UEFI; ECO previews diff |
| **7. Second CPU & bridges** | `mos6502`; opt-in UEFI serial/pixel cards; optional hard-mode policy | Two CPU families share one netlist; hard mode stays off by default |

## Open questions for later

* Bundle ports: expose `D0..D7` as one bundle port with fan-out, or 8 scalar pins with a visual grouping tag?
* Pull merging across flattened port boundaries: warn on `PullUp` + `PullDown`, or resolve to a deterministic rule?
* External ROM loading: raw flat binary only, or headered image with base address?
* Grid size for "attempt autofix" so undoable maze-routing stays fast inside UEFI frame budgets.
