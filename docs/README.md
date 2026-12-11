# Documentation Map

Documentation for `hackweek-2026-efi` is split by intent so active project reality stays separated from reusable methodology, AI prompts, and historical design logs.

## Active Project Docs (Live Reality)
* **[ROADMAP.md](ROADMAP.md)** — Remaining code hygiene, `r2.2` internal refactors, multi-platform harnesses (`wasm32`, `i686`), and shared crate extraction (`fb-ui` + `efi-shell`).
* **[PRESENTATION.md](PRESENTATION.md)** — Live 3–4 minute demo script and talking points.

## Methodology & Insights (Portable & Retrospective)
* **[methodology/playground.md](methodology/playground.md)** — *"Because We Can"*: playful systems engineering ethos.
* **[methodology/two-bargains.md](methodology/two-bargains.md)** — *"Machine Empathy vs. Negotiating Reality"*: why Ruby and Rust offer different creative postures.
* **[methodology/three-rewrites.md](methodology/three-rewrites.md)** — *"Three Rewrites to Reveal Reality"*: the `r0` -> `r1` -> `r2` iterative design pattern.
* **[insights/r2-retrospective.md](insights/r2-retrospective.md)** — Concrete co-change hotspots, facade bubbling, and `#[expect]` invariants observed during the `r2`/`r2.1` refactors.
* **[insights/anti-context-collapse.md](insights/anti-context-collapse.md)** — Post-mortem from a 100+ turn session on mitigating incremental accretion and context collapse.

## AI Collaboration & Prompt Templates
* **[ai/workflow-rules.md](ai/workflow-rules.md)** — Project-agnostic commit-by-commit rules, file-size ceilings, and *"kill your darlings"* design posture.
* **[ai/retro-prompt.md](ai/retro-prompt.md)** — Reusable post-session co-change and boundary retrospective prompt.
* **[ai/downstream-prompts.md](ai/downstream-prompts.md)** — Seed prompt, Concept-in-a-Box `README.md` blueprint template, and brain-dump distiller prompt.

## Downstream UEFI Catalog (`downstream/`)
* **[downstream/INDEX.md](downstream/INDEX.md)** — Functional index of 36 bare-metal UEFI project concepts (`0-*` idea-first vs. `1-*..9-*` protocol-first) sorted by estimated effort.
* **[downstream/upstream-shell-extraction.md](downstream/upstream-shell-extraction.md)** — Master extraction blueprint for carving `fb-ui` (zero-`alloc`) and `efi-shell` (`alloc`) out of `hackweek-2026-efi`.
* **[downstream/other-ideas.md](downstream/other-ideas.md)** — Additional smaller utility/sandbox project ideas for pressure-testing `fb-ui` and `efi-shell`.
* **[downstream/sg1000-efi/PLAN.md](downstream/sg1000-efi/PLAN.md)** — Sega SG-1000 console emulator extraction & build plan (plus Z80/TMS9918A hardware notes and ADR).
* **[downstream/backplane-efi/README.md](downstream/backplane-efi/README.md)** — Live digital/hybrid breadboard workbench design docs (`00-vibes.md` through `08-solver-roadmap.md`).

## Historical Archive (`archive/`)
Read-only chronicle of the project's `r0` -> `r1` -> `r2` evolution (all plans below are implemented in the current codebase):

* **`archive/r0-prototype/`** — Initial exploratory prototype plans (`FRIDAY.md`, `FRIDAY-EOD.md`, `WISHLIST.md`).
* **`archive/r1-split/`** — First `#![no_std]` library split (`ARCHITECTURE.md`, `r1-FIXES.md`, `POST-r1.md`).
* **`archive/r2-hardening/`** — Type-hardening & `Session` architecture plans (`R2_PLAN.md`, `R2_1_PLAN.md`).
