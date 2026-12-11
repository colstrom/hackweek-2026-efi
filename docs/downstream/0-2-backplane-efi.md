# backplane-efi

A bare-metal (`#![no_std]`, `#![no_main]`) **live digital backplane and electronics workbench** written in Rust—where VCV Rack meets a logic analyzer meets a perforated breadboard inside **UEFI firmware** before an operating system ever boots.

## Concept & Vibes

A late-night electronics bench before an OS exists: perforated breadboard, green soldermask, crisp silkscreen markings, blinkenlights, and a logic probe you can clip onto anything.

It borrows energy from three places without becoming any of them:
- **Modular synths:** Patch first, understand second; happy accidents count.
- **Zachtronics:** Real hardware constraints create the fun, and vanity metrics invite obsession without nagging.
- **ComputerCraft / redstone:** Programmable glue lives *inside* a physical, pin-bound space on the board, never above it.

### Core Design Rules

- **Real silicon over toy parts:** Weird pinouts, active-low control lines, and chip quirks (`WAIT_N`, `HALT`, bus contention) are free puzzles. Nobody has to author levels when real silicon misbehaves in interesting ways.
- **No puzzle police:** No par scores or arbitrary gates blocking progress. Let messy rigs work, then let the bench quietly show how hot, loud, or sprawling they are.
- **Faults are toys, not crashes:** A bus fight, floating reset, or backwards chip select lights up, names its drivers, and invites poking.
- **Nothing teleports:** Every module—including scripts—lives on the board and only sees what reaches its pins.
- **Anti-goals:** Not a full-machine console emulator, not analog SPICE, not a scripting IDE where code replaces wiring, and not a tutorial prison.

---

## Core Signal & Execution Model

- **4-State `Logic` Solver:** Every net resolves to `Low`, `High`, `HiZ`, or `Conflict` (`0` strong drivers -> weak `PullUp`/`PullDown` or `HiZ`; `1` strong driver -> that level; `>1` disagreeing strong drivers -> `Conflict`).
- **Bus Bundles:** Visual groupings (`D0..D7`, `A0..A15`) only—the solver always resolves individual scalar bits so miswired lines stay visible.
- **Two Execution Domains:**
  - *Bus Domain:* Deterministic cycle/delta budget per frame, decoupled from host FPS.
  - *Workbench Domain:* Camera pan, wire routing, live net probing, and paused single-step clock ticking.
- **Instruction-Boundary Silicon Adapters:** Callback-driven `no_std` CPU cores (`z80emu`, `mos6502`) run behind an instruction-boundary adapter that records read/write bus transactions onto pin/probe history and honors `WAIT` / `HALT` / `INT` without OS threads or stackful fibers.

---

## Component Lifecycle & Bench Workflow

Friction exists only to clarify commitment—never to waste time with fab timers or part scarcity:

| Stage | What Changes | Core Representation & Guardrails |
| :--- | :--- | :--- |
| **Breadboard** | Move parts, re-route wires, edit pins freely | Mutable draft; never silently breaks already-fabbed boards |
| **Silkscreen** | Lock pin names, side order, and bundle grouping | Freezes external `PinContract` while internal edits stay cheap |
| **Fabbed PCB** | Stamp out immutable copies to tuck away complexity | Immutable `DefId` + instance count; instant copies, zero grinding |
| **Resolder** | Swap a child part inside a PCB | Drop-in rebind when `PinContract` matches; triggers an **ECO Repinner** when pins differ |
| **Salvage** | Tear down a PCB | Lossless by default (returns child parts); lossy desoldering belongs only in opt-in hard mode |

### Nesting, Flattening & ECO Repinner

- **Topological Flattening with Provenance:** Sub-circuits are stored in a local `defs` table (`defs[i]` may only reference `defs[0..i]`, acyclic by construction) and flattened at build time while retaining provenance paths (`alu0/u3`) so `Conflict` attribution always names the exact culprit driver. Navigate in/out via breadcrumbs (`ROOT > UART_GLUE`) on the same canvas.
- **ECO Repinner Workflow:** When swapping a part whose `PinContract` changed, auto-match identical pin names (`D0..D7`, `CLK`), map deltas manually or via an offline `rhai` repinner script, preview dangling nets/invalidated waypoints, and apply as a single undoable transaction.
- **Wire Routing:** Supports `Auto` orthogonal L/Z-bends, pinned `Manual` waypoints that nearby part moves won't clobber, and an explicit, undoable `"Attempt Autofix"` maze-routing diff proposal.

---

## Key Features

- **Pin-Bound `rhai` Microcontroller Card:** `no_std` + `alloc` script card constrained to patched nets with a hard per-step operation budget (cannot wedge UEFI) and a vanity **power/thermal meter** driven by executed ops and pin toggles.
- **Logic Analyzer & Hover Diagnostics:** Hovering any wire or pin displays resolved `Logic`, recent transitions, and exact driver provenance. Ships with a hot-reloadable hex ROM card, manual/Hz clock, and bus LED bar so a fresh board reaches a blinkenlight in seconds.
- **Vanity Metrics (Side-Eye, Not Failure Gates):** Non-blocking readouts for **Power / Heat**, **Part & Wire Count**, and **Contention Time** (with optional hard-mode board policies for sustained `Conflict` damage).
- **Self-Contained Versioned Saves (`DocumentStore` + `postcard`):** Persists benches (local `defs` + root circuit + waypoints, never transient voltages) to optional writable ESP storage (`uefi::fs::FileSystem`) via externally tagged `BenchEnvelope` (`V1`, `V2`, ...) DTOs, keeping UEFI NVRAM strictly for display/scroll preferences.
- **Full Keyboard + `usb-tablet` Parity:** Usable like real test equipment via keyboard pin-stepping and shortcuts (`Tab`, `Enter`, arrows, hex entry) alongside `usb-tablet` panning, dragging, and probing.

---

## Architecture & Crates

```text
backplane-efi/
├── sim-core/        # #![no_std] + alloc: 4-state Logic, nets, flattening, postcard DTOs, rhai sandbox
├── bench-app/       # #![no_std] + alloc: camera, routing, probing, breadboard/PCB UX over fb-ui
├── bench-uefi/      # #![no_std], #![no_main]: efi_main, DocumentStore over SimpleFileSystem, bridges
└── bench-desktop/   # Optional host runner & BenchEnvelope CLI inspector
```

- **Core Crates:** `bitflags`, `bounded-integer`, `thiserror`, `serde` + `postcard` (`alloc`, `no_std`), `hashbrown`, `z80emu`, `ym2149-rs`, `mos6502`, `rhai` (`no_std` + `alloc`), and optional `monostate` (`MustBe!`) header guards.
- **Upstream Shell Requirements (`fb-ui` + `efi-shell`):** Text measurement (`measure_text`), `Canvas` sub-rect clipping, `stroke_rect` / orthogonal `draw_line`, expanded 8x8 ASCII glyphs (`^`, `~`, `@`, `#`, `*`, `=`, `'`), raw navigation key events, and `DocumentStore` over `SimpleFileSystem`.

---

## Starter Benches & Acceptance Criteria

### Milestone Starter Benches (Fun & Feel Validation)

1. **Two Switches and an Argument (Phase 1 — Dumb Bench):**
   - Wire two toggle switches onto one pull-down net -> LED + probe.
   - *Acceptance:* `0` drivers settles to `Low`; `Low` vs. `High` flips to `Conflict`; hovering immediately names both switches without opening a manual.
2. **Hand-Cranked Z80 Blinkenlight (Phase 2 — First Silicon):**
   - Wire manual clock + reset + `include_bytes!` hex ROM + `z80emu` + 8-bit LED bar with a patch point on `WAIT_N`.
   - *Acceptance:* Single-stepping 6 cycles visibly walks address/data buses to light the LED bar; pulling `WAIT_N` freezes bus state cleanly.
3. **Glue Block, Fabbed Twice (Phases 4 & 6 — Nesting, Fab, `rhai` & ECO):**
   - Breadboard an address decoder once, silkscreen its `PinContract`, fab `x2`, and wire in front of ROM + RAM / `ym2149-rs`.
   - *Acceptance:* Forcing dual chip-selects active points `Conflict` provenance inside the specific decoder instance (`dec1/u2`); swapping in a `rhai` card works with higher thermal readout; renaming `CS_N` -> `CE_N` previews and applies a clean undoable ECO.

### Technical Acceptance Criteria

- [ ] Clean `cargo check` across host (`aarch64-apple-darwin`) and both UEFI targets (`aarch64-unknown-uefi`, `x86_64-unknown-uefi`) from commit 1 with `#![deny(unsafe_code)]`.
- [ ] Hot simulation tick/settle loop runs allocation-free using dense integer IDs (`ModuleId(u16)`, `NetId(u16)`, `PinId(u16)`, `DefId(u16)`).
- [ ] `BenchEnvelope` (`postcard`) round-trips nested `SubcircuitDef` topologies and waypoints cleanly through `DocumentStore` on QEMU `fat:rw:.../esp`.
- [ ] `rhai` script cards enforce strict operation budgets so an infinite loop in user script never hangs the UEFI frame loop.
