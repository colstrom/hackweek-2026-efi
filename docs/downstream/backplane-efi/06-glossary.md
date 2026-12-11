# Glossary

Use one name per concept across `sim-core`, save DTOs, and HUD copy.

| Term | Meaning | Not this |
| :--- | :--- | :--- |
| **Backplane** | The whole workbench: modules, nets, probes, and clock controls | A fixed motherboard or console |
| **Net** | Connected pins plus an optional weak pull (`None`, `PullUp`, `PullDown`) | A single wire segment |
| **Wire** | Visual path (`Vec<Point>` + `Auto` / `Manual`) joining endpoints on a net | Electrical truth |
| **Bundle** | Visual grouping of related nets (`D0..D7`, `A0..A15`) | A single opaque word that hides miswired bits |
| **Contract** (`PinContract`) | External pin names, side order, and bundle tags locked at silkscreen | Internal layout or behavior |
| **Revision** (`DefId`) | Immutable blueprint entry in a bench's local `defs` table | Live RAM, registers, or net state |
| **Breadboard** | Mutable circuit draft where parts, routes, and pins move freely | A live-mutating parent of fabbed boards |
| **Silkscreen** | Step that freezes a `PinContract` while internal edits stay cheap | Final layout lock |
| **Fabbed PCB** | Immutable layout stamped from a revision with an instance count | A timer-gated craft item |
| **Resolder** | Rebinding a child `DefId` inside a PCB (drop-in when `PinContract` matches) | Editing the child definition in place |
| **Salvage** | Tearing down a PCB; lossless by default | Mandatory resource sink |
| **ECO** | Explicit, previewable rewire transaction when a `PinContract` changes | Silent best-effort reattachment |
| **Repinner** | Manual pin-map table or offline `rhai` script that emits an ECO | Runtime microcontroller logic |
| **Provenance** | Flattened instance path (`alu0/u3`) attached to drivers and probes | Flat module ID that hides where a fault lives |
| **Board policy** | Rules layered on top of `Logic` (warnings vs. heat/damage, lossless vs. lossy salvage) | Baked into `Low` / `High` / `HiZ` / `Conflict` |
| **Vanity metric** | Non-blocking readout (power/heat, part/wire count, contention time) | A fail state or gate |
