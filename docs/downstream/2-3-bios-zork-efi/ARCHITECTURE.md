# System Architecture & Data Model

## 1. Repository & Module Layout

To enable fast host-side unit testing (`cargo test --lib`) of the story graph and state transitions while compiling the UEFI binary for `x86_64-unknown-uefi`, pure domain logic is decoupled from UEFI protocol bindings:

```text
bios-zork-efi/
├── Cargo.toml
├── docs/
│   ├── ARCHITECTURE.md
│   ├── STAGE1_HII.md
│   ├── STAGE2_RENDERER.md
│   └── ROADMAP.md
└── src/
    ├── lib.rs                  # Pure #![no_std] narrative schema, predicates & rule engine (host-testable)
    ├── main.rs                 # UEFI #[entry] lifecycle, NVRAM boot check, Stage 1 -> Stage 2 handoff
    ├── state.rs                # Shared #[repr(C)] StoryState / IFR VarStore layout
    ├── nvram.rs                # UEFI Runtime Services variable read/write/reset helpers
    ├── stage1_hii/
    │   ├── mod.rs              # HII Package List registration & FormBrowser2::SendForm() wrapper
    │   ├── ifr_builder.rs      # Zero-alloc binary IFR opcode & UCS-2 string package builder
    │   └── config_access.rs    # EFI_HII_CONFIG_ACCESS_PROTOCOL (ExtractConfig, RouteConfig, Callback)
    └── stage2_tui/
        ├── mod.rs              # Custom event loop (SimpleTextInput + SimplePointer + speaker beeps)
        ├── layout.rs           # AMI/Award split-pane layout engine (tabs, item list, help pane, legend)
        ├── transition.rs       # Seamless vs. Hijack entry sequences
        ├── glitch.rs           # Deterministic cell corruption, palette shifts & ghost text mutators
        └── backend/
            ├── mod.rs          # ScreenBackend trait & Cell grid buffer
            ├── gop_vga.rs      # Primary: GraphicsOutput 8x16 IBM CP437 bitmap renderer
            └── text_out.rs     # Fallback: SimpleTextOutput 16-color console renderer
```

## 2. Three-Tier `StoryState` (`state.rs`)

`StoryState` is a fixed-size, `#[repr(C)]` structure shared directly as Stage 1's IFR `VarStore` buffer, Stage 2's active game state, and the UEFI NVRAM payload. Partitioning it into three tiers enables granular reset mechanics (including fake resets and escape rejections):

```rust
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub enum Stage {
    NativeHii = 0,
    CustomTui = 1,
}

#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub enum TransitionMode {
    Seamless = 0, // Stage 2 initially mirrors Stage 1 layout/colors without visual interruption
    Hijack = 1,   // Abrupt crash, static/palette inversion, scolding POST banner & error beeps
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct SurfaceBiosState {
    pub sanity: u8,               // 0..=100 (drives suppressif reveals & glitch intensity)
    pub bus_stability: u8,        // 0..=100 (drives palette shifts & scanline tearing)
    pub boot_order_mode: u8,      // OneOf selector value
    pub cpu_voltage_mv: u16,      // Numeric input value
    pub bios_flags: u32,          // Bitfield: LEGACY_FLOPPY, DISABLE_ACPI, HALT_ON_ERROR, OVERCLOCK_NB
    pub inventory_flags: u32,     // Bitfield: IRQ_13_KEY, CORRUPTED_BOOT_SECTOR, BASEMENT_JUMPER
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct ContainmentState {
    pub stage: Stage,
    pub transition_mode: TransitionMode,
    pub escape_attempts: u8,      // Incremented when player tries to "fix" or reset out of Stage 2
    pub containment_flags: u32,   // Active curses, unlocked hidden tabs ([THE BASEMENT]), lockouts
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MetaMemory {
    pub run_count: u8,            // Total boots / resets across playthroughs
    pub discovered_endings: u16,  // Bitmask of unlocked endings
    pub historical_flags: u32,    // Remembers major past actions across runs
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct StoryState {
    pub magic: u32,               // 0x425A4F52 ("BZOR")
    pub version: u16,
    pub surface: SurfaceBiosState,
    pub containment: ContainmentState,
    pub meta: MetaMemory,
}
```

## 3. Layered Reset & NVRAM Persistence (`nvram.rs`)

State is stored under a custom vendor `Guid` using `VariableAttributes::NON_VOLATILE | BOOTSERVICE_ACCESS | RUNTIME_ACCESS`.

| Trigger / Action | Tier 1 (`surface`) | Tier 2 (`containment`) | Tier 3 (`meta`) | Resulting Behavior |
| :--- | :--- | :--- | :--- | :--- |
| **Standard `F9` ("Load Setup Defaults")** | **Wiped** | **Wiped** (`Stage::NativeHii`) | **Preserved** (`run_count += 1`) | Re-enters Stage 1 looking clean, while HII strings reflect `meta` history (*"You already tried disabling ACPI last time."*). |
| **Containment `F9` (Escape Rejection)** | **Wiped** | **Preserved** (`Stage::CustomTui`, `TransitionMode::Hijack`) | **Preserved** | Pretends to reset, then triggers a Hijack crash back into Stage 2 with `escape_attempts += 1` and scolding text. |
| **True Factory Wipe ("Clear CMOS Jumper")** | **Wiped** | **Wiped** | **Wiped** | Deletes or zeroes the NVRAM variable for a completely fresh first run. |
| **`F10` ("Save & Exit Setup")** | **Saved** | **Saved** | **Saved** | Persists full `StoryState` to NVRAM, shows `"Saving to CMOS..."`, and triggers `ResetSystem(ResetType::WARM)`. |

## 4. Boot Execution Lifecycle (`main.rs`)

```text
[UEFI Entry]
     │
     ▼
Read NVRAM Variable ──(Missing/Invalid)──► Initialize Default StoryState (Stage::NativeHii)
     │
  (Found)
     ▼
Check state.containment.stage
     ├── Stage::NativeHii ──► Build HII Packages (patched with meta history)
     │                        └──► Run FormBrowser2::SendForm()
     │                             └──► Callback sets Stage::CustomTui & BrowserActionRequest::EXIT
     │
     └── Stage::CustomTui ──► Select ScreenBackend (GOP 8x16 CP437 primary, SimpleTextOutput fallback)
                              ├──► Run TransitionSequence (Seamless or Hijack)
                              └──► Enter Custom Split-Pane TUI Loop
```
