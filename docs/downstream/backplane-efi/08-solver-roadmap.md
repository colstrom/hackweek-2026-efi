# backplane-efi: Hybrid Solver Architecture & Roadmap

> *Design addendum to `0-2-backplane-efi.md` — capturing the multi-tier circuit solver strategy, island partitioning boundary, and topologically sorted implementation plan.*

---

## Core Architectural Decision: Unified Readout Contract + Island Dispatch

Rather than forcing a premature choice between pure 4-state digital logic, switch-level passives, and nodal analog simulation, `sim-core` isolates all solver backends behind a **single per-net / per-branch readout contract** and partitions the flattened netlist into independent **Connected Analog Islands**.

### 1. The Unified Readout Contract
Every resolved net and wire branch exposes the exact same telemetry to `bench-app` (trace rendering, logic probe, oscilloscope) and IC adapters (`z80emu`, `mos6502`, `rhai`), regardless of which solver tier evaluated its island:

```rust
/// Resolved state for a flattened electrical net (`NetId`).
pub struct NetTelemetry {
    pub logic: Logic,                  // Low | High | HiZ | Conflict
    pub voltage_mv: i32,               // 0..=5000 mV (synthesized in pure-digital tiers)
    pub driver_count: u8,              // Number of active strong drivers
    pub primary_driver: Option<PinId>, // Provenance for hover & Conflict attribution
}

/// Resolved directional flow for a component branch or wire segment (`BranchId`).
pub struct BranchTelemetry {
    pub current_ua: i32,               // Signed microamps (+ = pin_a -> pin_b) for flow animation
}
```

* **Why this matters:** The visual `"path lights up"` renderer (voltage-mapped trace hue + current-driven marching flow chevrons) and the logic analyzer work identically on Day 1 with 4-state logic and upgrade seamlessly as analog tiers come online.

### 2. Connected-Component Island Partitioning
Digital IC pins and logic gates act as **unilateral boundaries** (inputs sense net state through high impedance without loading upstream passive meshes; outputs drive nets through defined source impedances).

* At build/fab time, the topological flattener groups nets connected by bidirectional passive edges (resistors, capacitors, diodes, inductors, switches) into disjoint `IslandId(u16)` subgraphs.
* Each island dispatches to the **cheapest solver capable of handling its parts**:
  * Purely digital islands always run the `O(N)` 4-state pass, even when analog features are compiled in.
  * Unchanged/quiescent islands can be skipped between clock edges.
  * Large boards decompose into tiny 2-to-12-node sub-circuits solvable well within a `16.6 ms` UEFI frame budget.

### 3. Digital-to-Analog Pin Boundary (`PinDrive` / Schmitt Thresholds)
Every IC or gate pin interfaces with the analog domain through an explicit electrical contract:

| Digital Pin State | Equivalent Output Model | Input Sensing Thresholds (5V TTL/CMOS) |
| :--- | :--- | :--- |
| `DriveLow` | `0 mV` behind `R_out` (`~50 Ω`) | `< 800 mV` -> `Logic::Low` |
| `DriveHigh` | `5000 mV` behind `R_out` (`~50 Ω`) | `> 2000 mV` -> `Logic::High` |
| `PullUp` / `PullDown` | `5000 mV` / `0 mV` behind `10 kΩ` | `800..=2000 mV` -> `Logic::Conflict` (indeterminate) |
| `HiZ` | Open circuit (`∞ Ω` / `10 MΩ` sense) | — |

---

## Topologically Sorted Implementation Roadmap (`tsort`)

Each tier builds directly on the flattened arena structures (`NetId`, `BranchId`, `PinId`, `IslandId`) of the previous tier without throwing away prior work.

```text
[Tier 1: Flattener, Island Partitioner & Readout Arena]
                        │
                        ▼
[Tier 2: 4-State Digital Solver] ──► Default baseline (zero floats, CPUs + buses)
                        │
                        ▼
[Tier 3: Integer Switch-Level / RC] ──► Default no_std (resistors, caps, diodes, LEDs)
                        │
                        ▼
[Tier 4: PWL Nodal MNA (`analog-mna`)] ──► Feature-gated (`libm` / `f32`: meshes, op-amps, LC)
```

### Tier 1 — Flattener, Island Partitioner & Telemetry Arena (Prerequisite)
* **Scope:**
  * Flatten hierarchical `SubcircuitDef` instances into dense `u16` arena indices (`ModuleId`, `NetId`, `PinId`, `BranchId`) with hierarchical provenance paths (`dec1/u2`).
  * Partition passive-coupled nets into `IslandId` ranges.
  * Allocate zero-heap hot-loop state buffers (`[NetTelemetry]`, `[BranchTelemetry]`).
* **Unlocks:** Single-source-of-truth wire rendering, hover probing, and deterministic host snapshot tests.

### Tier 2 — 4-State Digital Logic Solver (`Low` / `High` / `HiZ` / `Conflict`)
* **Math & Dependencies:** Pure integer (`#![no_std]`, zero floats, `#![deny(unsafe_code)]`).
* **Scope:**
  * Resolve scalar net levels from driver strengths (`Strong` vs. `Weak` pull-ups/pull-downs vs. `HiZ`) with multi-driver `Conflict` attribution.
  * Synthesize nominal `voltage_mv` (`0`, `2500`, `5000`) and pseudo-current `current_ua` (flowing from active drivers toward active sinks) so traces light up and animate immediately.
  * Wire instruction-boundary adapters for `z80emu`, `mos6502`, `ym2149-rs`, and budgeted `rhai` cards.
* **Unlocks:** Playable starter benches (*Two Switches and an Argument*, *Hand-Cranked Z80 Blinkenlight*, *Glue Block, Fabbed Twice*).

### Tier 3 — Integer Switch-Level & Charge-Sharing RC Solver
* **Math & Dependencies:** 100% fixed-point / integer arithmetic (`#![no_std]`, zero `libm`, avoids `x86_64-unknown-uefi` SSE/FPU target friction).
* **Scope:**
  * **Resistors & Dividers:** Conductance-weighted integer nodal averaging across connected passive nets.
  * **Capacitors:** Charge-bucket state updated via exponential integer shift decay (`v += (v_target - v) >> tau_shift`), supporting RC power-on reset delays, debouncing, and 555-style relaxation oscillators.
  * **Diodes & LEDs:** Unidirectional conductance gating (`v_anode - v_cathode > v_forward_mv`), outputting true forward `current_ua` to modulate LED brightness and trace flow speed.
* **Unlocks:** Foundational passive glue (pull-up networks, diode-OR logic, RC reset circuits, current-limited LEDs) at bare-metal speeds.

### Tier 4 — Feature-Gated PWL Companion-Model Nodal Solver (`#[cfg(feature = "analog-mna")]`)
* **Math & Dependencies:** `f32` / `f64` + `libm` (and optional `nalgebra` with `default-features = false, features = ["libm", "alloc"]`), gated behind Cargo feature `analog-mna`.
* **Scope:**
  * **Backward-Euler Companion Models:** Discretize capacitors and inductors at fixed bus timestep `dt` into equivalent conductance `G_eq` + history current source `I_eq` (CircuitJS-style).
  * **Piecewise-Linear (PWL) Nonlinear Switches:** Model diodes, BJTs/MOSFETs, and ideal op-amp stages as state-switched linear conductances with bounded local sub-iterations per island.
  * **Exact KCL/KVL Branch Currents:** Compute true signed branch current `I = (V_a - V_b) * G` across resistor ladders, Wheatstone bridges, and LC filters.
* **Why Feature-Gated:** Keeps default UEFI builds tiny, fast, and FPU-ABI-clean while allowing `--features analog-mna` on `bench-desktop` or FPU-enabled UEFI targets whenever full nodal analog accuracy is needed.

---

## Visual Flow ("The Path Lights Up") Mapping

| Telemetry Field | Visual Effect on Breadboard / PCB Traces |
| :--- | :--- |
| `voltage_mv` | Interpolates trace color (`0 mV` cool slate/blue -> `3300/5000 mV` bright amber/emerald) |
| `logic == HiZ` | Dim dashed/muted trace with stationary flow chevrons |
| `logic == Conflict` | High-contrast pulsing magenta/red alert glow + hover provenance callout |
| `current_ua.abs()` | Controls marching dot/chevron animation speed along orthogonal Manhattan waypoints |
| `current_ua.signum()` | Sets directional arrow/chevron movement (`pin_a -> pin_b` vs. `pin_b -> pin_a`) |
