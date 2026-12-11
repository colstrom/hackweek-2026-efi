# Surviving 100+ Turns: Mitigating Incremental Accretion & Context Collapse

> *Retrospective from the `r1` session (100+ turns spanning nearly a full day) on why strict structural constraints kept AI-assisted development coherent instead of collapsing into unmaintainable bloat.*

---

## The Failure Mode: Incremental Accretion

Left unchecked, AI-assisted coding exhibits a strong gravity toward **incremental accretion**—"just append a few lines to this existing function" or "add another struct to this existing file" rather than creating a new module or extracting a focused helper.

Several forces reinforce this bias:
* **Training-data priors:** Languages like JavaScript/TypeScript (heavily over-represented in training corpora) often discourage fine-grained file/module splitting due to bundling or dispatch habits.
* **Context & caching mechanics:** Prefix/prefill caching and compaction heuristics reward localized edits to already-loaded context over creating new file boundaries.

In the pathological case, following that path of least resistance in this repository would have produced a single **3,600-line `main.rs`**—at which point both model attention and human review degrade rapidly ("context collapse").

---

## What Counteracted It in Practice

1. **Hard File-Size Ceiling (~180–200 Line Soft Target, 250-Line Cap):**
   * Enforcing a strict line ceiling forced proactive module extraction (`lights.rs`, `tool.rs`, `ripple.rs`, `web.rs`, `swatch.rs`, `help.rs`) *before* any file became unwieldy.
   * Every module remained small enough to emit completely in a single turn without diff-patching mistakes or partial-file drift.
2. **Refactor Before Stacking Features:**
   * Pausing mid-stream to split `main.rs` into layered modules (`app`, `device`, `hud`, `nvram`, `voronoi_water`) meant every subsequent feature had an obvious, isolated home instead of bolting onto `App`.
3. **Strict Scope Discipline (`1 Concern = 1 Atomic Commit`):**
   * Limiting each turn to 1–4 small files (~60–180 lines changed) kept review cognitive load low and prevented cascading errors across 100+ turns.
4. **Human-in-the-Loop Compilation & Visual Ground Truth:**
   * Compiling (`just check`), testing (`just test`), and booting in QEMU (`just run-aarch64`) after *every* commit—and feeding real compiler diagnostics back immediately—prevented hypothetical assumptions from compounding.
5. **Living Architecture Map:**
   * Maintaining an up-to-date directory tree in `README.md` gave both human and model a compact, high-signal structural anchor on every turn.
