# Docs

Design notes for a bare-metal digital backplane built on top of the shell extracted from `hackweek-2026-efi`.

## Reading order

1. [00-vibes.md](00-vibes.md) — Feel, design rules of thumb, mechanics, anti-goals.
2. [01-design.md](01-design.md) — Signal model, routing, breadboard-to-PCB lifecycle, flattening, repinner, scripting.
3. [02-upstream-shell.md](02-upstream-shell.md) — Boundary with `efi-shell`, lift list, friction points, wishlist.
4. [03-storage-and-versioning.md](03-storage-and-versioning.md) — `alloc` vs. zero-alloc, `DocumentStore`, local `defs`, `postcard` + `monostate`.
5. [04-crates.md](04-crates.md) — Selected crates in integration order, plus ruled-out options and why.
6. [05-roadmap.md](05-roadmap.md) — Workspace shape, phased exit checks, open questions.
7. [06-glossary.md](06-glossary.md) — Shared terms so code, saves, and UI do not drift.
8. [07-starter-benches.md](07-starter-benches.md) — Three small rigs to test whether the bench is actually fun.
9. [08-solver-roadmap.md](08-solver-roadmap.md) — Hybrid digital/RC/nodal solver architecture and island dispatch roadmap.

## Ground rules

* Keep `docs/` ahead of cleverness: if a feature fights `00-vibes.md`, cut or demote it.
* Gate compilation on host + `aarch64-unknown-uefi` + `x86_64-unknown-uefi` from commit 1.
* Treat NVRAM as preferences only; bench state belongs in `DocumentStore`.
