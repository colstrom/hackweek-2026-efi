# Design

## Concept

A **live digital backplane**: VCV Rack meets a logic analyzer meets a breadboard. Modules expose real pinouts, wires form shared nets, and nothing pretends to be analog. No level progression required—real chip quirks (`WAIT`, `HALT`, active-low chip selects, multiplexed buses, contention) create Zachtronics-style puzzles on their own.

Primary target is bare-metal UEFI (`aarch64-unknown-uefi`, `x86_64-unknown-uefi`) on top of the shell extracted from `hackweek-2026-efi`, with host tests and an optional desktop/WASI host driven by the same `#![no_std]` core.

## Core signal & graph model

* **`Logic` (4 states):** `Low`, `High`, `HiZ`, `Conflict`.
* **Net:** Connected pins plus optional weak pull (`None`, `PullUp`, `PullDown`).
  * `0` strong drivers -> weak pull or `HiZ`.
  * `1` strong driver -> that level.
  * `>1` disagreeing strong drivers -> `Conflict`.
* **Bus bundles:** UI grouping (`D0..D7`, `A0..A15`) only. The solver still resolves individual bits so miswired lines stay visible.
* **Module contract:** Modules do not share memory. Each step reads resolved net states, updates internal state, and declares pin drives.
* **Two execution domains:**
  * *Bus domain:* deterministic cycle/delta budget per frame, independent of host FPS.
  * *Workbench domain:* camera, routing, probing, paused single-step.

## Adapting trait-driven silicon crates

Crates like `z80emu` expect to call host `Memory` / `Io` traits mid-instruction. Avoid OS threads (unavailable on UEFI) and stackful fibers (unsafe, arch-specific).

1. Prefer transaction-stepped cores where available.
2. For callback-driven CPUs, start with an **instruction-boundary adapter**: expose a local bus view during a step, record read/write transactions onto pin/probe history, and honor `WAIT` / `HALT` / `INT` between steps. Defer mid-instruction `WAIT` stretching until the core bench is fun.

## Wire routing

Store each wire as ordered waypoints (`Vec<Point>`) plus routing mode:

* **`Auto`:** simple orthogonal L/Z-bend (no maze solver). Recomputes when endpoints move.
* **`Manual`:** pinned once the user drags an elbow or adds waypoints. Moving nearby parts will not clobber it.
* **Attempt autofix:** explicit grid/maze pass that proposes new routes as an undoable diff (accept or revert). Never runs silently.

## Component lifecycle

| Stage | What changes | Core representation |
| :--- | :--- | :--- |
| **Breadboard** | Move parts, re-route, edit pins freely | Mutable draft |
| **Silkscreen** | Lock pin names, side order, bundle grouping | Frozen `PinContract` |
| **Fabbed PCB** | Immutable layout; batch of `N` instances | Immutable `DefId` + instance count |
| **Resolder** | Swap a child part on a PCB | Rebind child `DefId` if `PinContract` matches; otherwise run a repinner ECO |
| **Salvage** | Tear down a PCB | Lossless by default (returns child parts, decrements count) |

Guardrails:

* No fab queues, wait timers, or part scarcity in default mode. The stages exist for clarity and commitment.
* Electrical damage (sustained `Conflict` heat, over-current) and lossy desoldering belong in a **board policy**, not `Logic`. `Logic::Conflict` always detects contention; policy decides whether it lights a warning or fries a part.

## Nesting & flattening

* Author sub-circuits on a breadboard with an explicit port table.
* Instantiate by **flattening** into the parent netlist at build/load time, keeping provenance paths (`alu0/u3`) so `Conflict` attribution still names the real driver.
* Navigate in/out with a breadcrumb stack (`ROOT > UART_GLUE`) on the same canvas.
* Keep definitions topological: `defs[i]` may only instantiate `defs[0..i]`. Acyclic by construction.

## Repinner (ECO workflow)

Separate **pin contract** (external signature) from **revision** (internal layout). Same contract = drop-in resolder. Changed contract = explicit rewire plan:

1. Auto-match identical pin names (`D0..D7`, `CLK`).
2. Fill the delta via a manual pin-map table or a `rhai` repinner script.
3. Emit a validated plan (`map`, `tie`, `split`, `leave_open`), preview dangling nets and invalidated waypoints, apply as one undoable transaction.

## Scripting (`rhai`)

* Runtime scripting is a **pin-bound microcontroller card**: it only sees patched nets, never teleports state across the board.
* Enforce a hard operation budget per step so a script cannot wedge firmware.
* Track a vanity **power / thermal** meter driven by real execution (ops executed + pin toggles), not a static penalty. Raw gate/chip networks naturally look leaner than busy-polling scripts.
* Offline repinner scripts do not count toward runtime power.

## Diagnostics & blank-ROM antidote

* Hovering any wire or pin shows resolved `Logic`, recent transitions, and *which* module/provenance is driving it.
* Ship a hot-reloadable hex ROM card, single-step clock, and bus LED bar so a fresh board reaches a blinkenlight fast.
