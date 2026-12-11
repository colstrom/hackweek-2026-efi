# Starter Benches

Build these in order. Each one tests a piece of the feel before you earn more modules.

## 1. Two switches and an argument

* **Phase:** 1 (dumb bench)
* **Parts:** 2 toggle switches (`HiZ` when off, `Low` / `High` when driving), 1 pull-down net, 1 LED, 1 probe.
* **Wire it:** Both switches onto the same net -> LED.
* **What it tests:**
  * `0` drivers settles to `Low` via pull-down instead of pretending nothing happened.
  * `Low` vs. `High` flips the net to `Conflict`.
  * Hovering the net names *both* switches immediately.
* **Fun check:** Does causing and clearing a bus fight feel legible without opening a manual?
* **Cut if:** You need a paragraph of text to explain why the LED is neither on nor off.

## 2. Hand-cranked Z80 blinkenlight

* **Phase:** 2 (first silicon)
* **Parts:** Manual clock (single-step + slow Hz), reset button, `include_bytes!` ROM (tiny loop writing alternating values to an output port or address), `z80emu`, 8-bit LED bar, address/control probe.
* **Wire it:** Clock + reset -> CPU; address/data + read/write/chip-select lines -> ROM and latch/LED bar; leave a patch point on `WAIT_N`.
* **What it tests:**
  * Blank-ROM antidote works: something moves in seconds.
  * Pulling `WAIT_N` or single-stepping makes bus activity feel physical instead of like a log file.
  * Miswiring chip select produces broken behavior you can actually diagnose.
* **Fun check:** Is stepping 6 cycles by hand weirdly satisfying?
* **Cut if:** Wiring the minimum viable rig feels like data entry (that means bundles or defaults are missing).

## 3. Glue block, fabbed twice

* **Phase:** 4 (nesting & fab), revisited in Phase 6 (`rhai` + repinner)
* **Parts:** A small address-decode / chip-select sub-circuit breadboarded once, silkscreened, fabbed x2, and wired in front of two targets (e.g. ROM + RAM, or RAM + `ym2149-rs`).
* **Wire it:** High address lines + control strobes -> each decoder -> target chip select.
* **What it tests:**
  * Breadboard -> silkscreen -> fab feels like tidying a desk, not filling out paperwork.
  * Forcing both targets active at once triggers `Conflict` with provenance pointing *inside* the right decoder (`dec1/u2`).
  * Later: replacing the decoder with a `rhai` card works, and the power/heat meter quietly makes the raw decoder look smug.
  * Later still: renaming `CS_N` -> `CE_N` exercises an ECO repinner with preview + undo.
* **Fun check:** Do you actually *want* to box up the tangle once it works?
* **Cut if:** Breadcrumbs feel like managing nested windows instead of zooming into a part on the same bench.
