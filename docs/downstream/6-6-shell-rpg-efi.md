# shell-rpg-efi

A bare-metal (`#![no_std]`, `#![no_main]`) resident dungeon crawler and interactive world written in Rust that registers **`EFI_SHELL_DYNAMIC_COMMAND_PROTOCOL` verbs** directly into the **UEFI Shell (`Shell>`)**—turning `fs0:\>` into a living text-and-GOP adventure where standard shell commands coexist with custom magic spells (`look`, `cast`, `brew`, `scry`).

## Concept & Vibes

Most UEFI apps take over the whole screen and exit when finished. Instead, `shell-rpg-efi` installs resident `EFI_SHELL_DYNAMIC_COMMAND_PROTOCOL` handlers into Boot Services and exits *back to the UEFI Shell prompt*. Suddenly, your normal `Shell>` command line gains new built-in verbs with full `--help` manpages (`help quest`): typing `look` describes the room you're standing in, `cast spark` drains your NVRAM mana pool and mutates environment variables (`%MANA%`, `%HP%`), `brew` writes actual `.potion` files onto `fs0:\`, and typing `scry` temporarily hijacks the GOP framebuffer to render a 60 FPS animated crystal-ball viewport before returning cleanly to the `Shell>` prompt!

### Design Rules & Anti-Goals
- **Seamless Shell citizenship:** Respect `Shell>` command-line conventions, exit codes (`SHELL_SUCCESS`), and `SimpleTextOutput` colors so the game feels like an undocumented feature built into EDK2 itself.
- **Anti-goals:** Avoid hooking or breaking standard shell commands (`ls`, `cd`, `map`); add new verbs cleanly via `EFI_SHELL_DYNAMIC_COMMAND_PROTOCOL`.

## Key Features

- **Multi-Verb `EFI_SHELL_DYNAMIC_COMMAND_PROTOCOL` Suite:** Registers 4–5 resident shell commands (`look`, `move`, `cast`, `scry`, `quest`) with custom `GetHelp` manpages and `CommandHandler` dispatchers.
- **NVRAM + Shell Env-Var World State:** Persists player stats, room flags, and inventory in UEFI NVRAM while mirroring live `%HP%`, `%GOLD%`, and `%ROOM%` values into UEFI Shell environment variables (`SetEnv`) so you can inspect them with standard `set` commands!
- **On-Demand GOP `scry` Crystal Ball (`[scry]`):** Running `scry` opens a temporary, `usb-tablet`-interactive GOP portal rendering a procedural pixel-art map of discovered dungeon rooms and glowing ley lines, returning to the text shell on `Esc` or `Q`.
- **ESP Artifact Crafting (`brew`):** Writing or reading specific items interacts with `\QUEST\` files on `SimpleFileSystem`, letting you craft real `.efi` or `.txt` scrolls on disk.

## Design & Architecture Notes

- **QEMU Hardware & Flags:** Include EDK2's `Shell.efi` on the ESP (`\EFI\BOOT\BOOTAA64.EFI` or launched via `startup.nsh` after loading `shell-rpg-efi.efi` as a driver/resident image). Note: to stay resident in memory after returning to the shell, either build as a `UEFI_DRIVER` (`subsystem = "efi-boot-service-driver"`) or launch `Shell.efi` as a child image via `LoadImage`/`StartImage`.
- **Firmware Traps & Edge Cases:**
  - `EFI_SHELL_DYNAMIC_COMMAND_PROTOCOL::CommandHandler` receives `SystemTable`, `ShellParametersProtocol` (`Argc` / `Argv` as `*const *const u16`), and `ShellProtocol`. Parse `Argv` safely into bounded `&str` slices via `StackBuf` without panicking on empty or malformed arguments.
  - Cleanly release exclusive GOP ownership when `scry` closes so the UEFI Shell console resumes printing cleanly without garbled cursor positions.
- **Upstream Shell Pressure-Test (`fb-ui` / `efi-shell`):** Tests transient GOP session lifecycle (acquiring and releasing `Display` + `UsbTablet` mid-session rather than owning them for the entire VM lifetime).

## Acceptance Criteria

- [ ] Registers custom `EFI_SHELL_DYNAMIC_COMMAND_PROTOCOL` commands (`look`, `move`, `cast`, `scry`) that appear in UEFI Shell `help` output.
- [ ] Executing verbs at the `Shell>` prompt advances world state, updates `%HP%`/`%ROOM%` shell environment variables, and persists progress in UEFI NVRAM.
- [ ] Running `scry` opens an interactive 60 FPS GOP dungeon map with `usb-tablet` pan/inspect and cleanly returns control to the `Shell>` prompt on exit.
- [ ] All command parsers, dungeon graph transitions, and combat/spell rules pass `cargo test --lib` with `#![deny(unsafe_code)]`.
