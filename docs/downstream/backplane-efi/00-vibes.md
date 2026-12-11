# Vibes & Mechanics

## What this feels like

A late-night electronics bench before an OS exists: perforated breadboard, soldermask, silkscreen, blinkenlights, and a probe you can clip onto anything.

It borrows energy from three places without becoming any of them:

* **Modular synths:** patch first, understand second; happy accidents count.
* **Zachtronics:** constraints create the fun, and metrics invite obsession without nagging.
* **ComputerCraft / redstone:** programmable glue inside a physical-feeling space, never above it.

## Design rules of thumb

* **Real silicon over toy parts.** Weird pinouts, active-low control lines, and chip quirks are free puzzles. Nobody has to author levels when `WAIT`, `HALT`, and chip select already misbehave in interesting ways.
* **No puzzle police.** There is no "par score" blocking progress. Let messy rigs work, then let the bench quietly show how hot, loud, or sprawling they are.
* **Friction should mean something.** Good friction clarifies commitment (breadboard -> silkscreen -> fabbed PCB). Bad friction wastes time (waiting on fab timers, hunting scarce parts, hand-routing `D0..D7` every time RAM moves).
* **Faults are toys, not crashes.** A bus fight, floating reset, or backwards chip select should light up, tell on itself, and invite poking.
* **Nothing teleports.** Every module—including scripts—lives on the board and only knows what reaches its pins.

## The loop

1. **Poke:** toggle a switch, pulse a clock, watch an LED or hex bar move in seconds.
2. **Miswire:** cause contention or bad timing; hover a net to see who is fighting whom.
3. **Tidy:** pin a few elbows, try autofix, keep it or undo it.
4. **Commit:** lock a pinout, stamp out copies, tuck complexity behind a clean package.
5. **Refactor:** swap a compatible part in place, or run an ECO repinner when a pinout shifts.
6. **Overreach:** wire a pre-boot chip to something mildly cursed on the host and see what happens.

## Mechanics & what they're for

| Mechanic | Emotional job | Guardrail |
| :--- | :--- | :--- |
| **Breadboard** | Low-stakes mess; rip things up freely | Never silently breaks already-fabbed boards |
| **Silkscreen** | "I mean *these* pins" | Internal cleanup stays painless once pins are set |
| **Fabbed PCB** | Turn a tangle into a trusted block | Instant copies; no timers or grinding |
| **Resolder** | Field repair and upgrades | Drop-in when pins match; explicit ECO when they don't |
| **Salvage** | Undo commitment without guilt | Lossless by default; lossy salvage belongs in hard mode |
| **Repinner** | Make refactors feel like bench work | Preview the mess before committing; one undo back |
| **Script card** | Escape hatch and glue microcontroller | Pin-bound; power/heat meter makes raw logic feel crisp |
| **Attempt autofix** | Relief from rat's nests | Proposal, never ambush |

## Vanity metrics (opt-in pride, not gates)

Metrics work best as side-eye, not failure states:

* **Power / heat:** makes a busy-polling script feel heavy next to a tiny decoder.
* **Part & wire count:** rewards clean factoring without punishing curiosity.
* **Contention time:** turns bus fights into something you can tune out instead of hide.

Hard mode—frying over-driven parts, lossy desoldering—is for the mood where consequences are the point. Default mode assumes you are here to tinker.

## Aesthetic cues

* Crisp bitmap text, hard edges, high-contrast status indicators—logic analyzer, not glossy 3D.
* Visual separation between stages: perforated grid for breadboards, soldermask tint and silkscreen markings for PCBs.
* Quiet when idle. Motion should mean a clock ticked, a bus changed, or your hand moved.
* Usable without a mouse. Clicking pins is nice; stepping a board from a keyboard feels like test equipment.

## Anti-goals

* **Not a full-machine emulator.** If you want a ready-made computer, boot one.
* **Not SPICE.** Digital states plus contention beat fake analog math here.
* **Not a scripting IDE.** If writing code replaces wiring, the script card got too big.
* **Not a tutorial prison.** A working blinkenlight beats ten pages of theory.
