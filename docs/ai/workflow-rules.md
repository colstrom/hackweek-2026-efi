# AI Pair-Programming Workflow & Rules

> *Usage note: Include **Session Kickoff & Phase 1** when seeding a fresh session with a source bundle and plan. Omit Phase 1 and start at **Phase 2** when introducing these rules mid-session.*

---

## Core Design Posture

* **Kill Your Darlings:** Just because something was built a certain way in an earlier pass does not mean it should survive. Treat early structure as scaffolding, not a permanent contract.
* **Nothing Is Sacred, Everything Is Permitted:** During exploratory and pre-release work, breaking internal changes are encouraged whenever they yield a cleaner, more honest design. Let direct friction from using and testing the code dictate better abstractions.
* **Extract, Don't Accrete:** Prefer creating a new focused module or helper function over appending lines onto an existing file or function that is already doing enough.

---

## Session Kickoff & Phase 1: Plan Review (Fresh Session)

A fresh session starts with two inputs:
1. A source bundle with `// path/to/file` delimiters at the top of each file.
2. A proposed plan for the current round of work.

**Before writing any code:**
* Review the proposed plan against the source bundle to verify it is sensible, complete, and ordered cleanly.
* Challenge assumptions or propose better decompositions, reordering, or simplifications if they will make the design cleaner or execution smoother.
* **Stop and wait for agreement** before emitting any implementation code.

---

## Phase 2: Commit-by-Commit Execution (`1 Concern = 1 Commit`)

Once a plan is agreed upon (or when continuing mid-session), step through work **one atomic commit at a time** (typically 1–4 focused files per turn):

1. **AI Turn:** Provide the full updated content of the file(s) for the current commit:
   * Prefix every code block with `// path/to/file` followed by a blank line.
   * Never use `// ... existing code ...` placeholders—always emit complete, copy-pasteable code.
   * Keep every single source file and fenced code block strictly under **250 lines** (soft target: **180–200 lines**; 300+ lines risks output truncation).
   * Place `#[cfg(test)]` modules in a separate fenced code block when a file approaches the size limit.
   * Preserve existing `///` doc comments and explanatory inline comments unless outdated by the change; **defer writing new doc comments to a separate pass**.
   * End with a concise, descriptive `git commit -m "..."` suggestion.
2. **Human Turn:** Review and apply the changes, run the project's build/test/lint checks, and commit. If anything is tweaked manually, share what changed (or upload the updated file) so context stays in sync.
3. **Advance:** Proceed to the next commit only after the current step compiles and passes checks.

---

## Visibility & Safety Hygiene

* **Tightest Sensible Visibility:** Keep internal items private or crate-scoped (`pub(crate)` / `pub(super)`) so dead-code analysis catches unused code; reserve `pub` for intentional library boundaries or trait/derive requirements.
* **Explicit Unsafe & Lint Suppressions:** Isolate unavoidable `unsafe` behind narrow, documented boundaries with `// SAFETY:` comments, and prefer scoped `#[expect(..., reason = "...")]` over blanket `#[allow(...)]`.
* **Verify Before Assuming:** Never guess external crate signatures or optional platform/hardware capabilities—check exact APIs first and model optional capabilities explicitly.
