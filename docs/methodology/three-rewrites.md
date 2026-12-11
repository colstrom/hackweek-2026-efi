# Three Rewrites to Reveal Reality (`r0` -> `r1` -> `r2`)

A deliberate, three-pass iterative design pattern for exploratory systems programming—designed to let real hardware constraints and lived ergonomics dictate architecture instead of upfront guesswork.

---

## The Three Passes

### `r0`: Exploratory Prototype (Built to Be Thrown Away)
* **Purpose:** Explore the problem space, validate hardware/firmware assumptions, and build a mental model.
* **Rules:**
  * Optimize for feedback speed over cleanliness—put state in `main.rs`, test raw protocols, and get pixels or packets moving on screen immediately.
  * Explicitly treat `r0` as disposable scaffolding. Do not agonize over module boundaries before you know where the real friction lives.
* **In this repo:** `docs/archive/r0-prototype/` (`FRIDAY.md`, `FRIDAY-EOD.md`, `WISHLIST.md`) — getting `aarch64`/`x86_64` UEFI GOP, `CNTVCT_EL0`/`RDTSC` frame pacing, `UsbIo` interrupt transfers, and shader physics working in a flat binary.

### `r1`: First Structural Guess (Also Expected to Be Disposable)
* **Purpose:** Carve the working prototype into what you *think* a clean module topology looks like.
* **Rules:**
  * Separate platform-agnostic core logic (`#![no_std]`, host-testable) from hardware/OS adapters (`uefi/*`).
  * Eliminate obvious duplication and establish compiler/lint guardrails (`unsafe_code = "deny"`, `unwrap_used = "warn"`).
  * Expect `r1` to reveal awkward seams once you actually live with it.
* **In this repo:** `docs/archive/r1-split/` (`ARCHITECTURE.md`, `r1-FIXES.md`, `POST-r1.md`) — splitting `src/lib.rs` out of `src/main.rs`, removing global atomics, and uncovering co-change friction in `App`, `pointer_dispatch.rs`, and HUD hit-testing.

### `r2`: Rewrite Driven by Lived Ergonomics ("Make It Right")
* **Purpose:** Reshape internal ownership, types, and boundaries based on what it actually felt like to use, test, and extend `r1`.
* **Rules:**
  * **Nothing internal is sacred:** Preserve externally observable behavior and invariants while freely redesigning internal state machines.
  * **Encode invariants in types ("parse, don't validate"):** Replace scattered runtime `.clamp()` / `.max(1)` checks and raw bitmasks with domain types (`NonZeroUsize`, `BoundedI32`, `bitflags`, discrete enums).
  * **Consolidate split ownership:** Where `r1` forced multi-file co-changes, merge layout and behavior behind single-source-of-truth abstractions (`Session`, `TopBarLayout`, `WaterImpulse`).
* **In this repo:** `docs/archive/r2-hardening/` (`R2_PLAN.md`, `R2_1_PLAN.md`) and `docs/insights/r2-retrospective.md`.

---

## Why This Beats Upfront Architecture
1. **You cannot predict hardware quirks from a whiteboard:** `XhciDxe` sync timeouts, `BootServices::stall()` 10ms rounding, and paused strobe edge cases only surface when running real code in `r0`.
2. **Permission to throw code away removes fear:** Knowing `r0` and `r1` are temporary keeps you from over-engineering speculative abstractions too early—or defending bad ones out of sunk-cost fallacy.
3. **Cross-project extraction waits until `r2+`:** Just as `r2` reveals the true boundaries *within* one app, building multiple downstream apps (`sg1000-efi`, `backplane-efi`) reveals the true boundaries *between* shared libraries (`fb-ui`, `efi-shell`).
