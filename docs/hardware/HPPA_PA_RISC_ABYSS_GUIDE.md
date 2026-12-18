# HP PA-RISC (`hppa`) Bare-Metal & `rustc_codegen_gcc` Abyss Guide

> *For when `aarch64-unknown-uefi` feels too mainstream: bridging Apple Silicon (`aarch64-apple-darwin`) to 1990s HP PA-RISC (`hppa-unknown-none`, HP 9000 C3700 / `qemu-system-hppa`) via GCC's `libgccjit` backend and HP's PDC/IODC boot firmware.*

---

## 1. Why LLVM & `cargo-zigbuild` Fail on `hppa`

* **No LLVM Backend:** Upstream LLVM has never had a PA-RISC (`hppa`) target, which rules out standard `rustc` and `cargo zigbuild` (since `cargo-zigbuild` still relies on `rustc` + LLVM for codegen and only uses Zig as a linker/C wrapper).
* **GCC Still Maintains `hppa`:** Because Debian (`hppa` port), Gentoo, and the Linux kernel still support PA-RISC, upstream **GCC** (`hppa-linux-gnu-gcc` / `hppa64-linux-gnu-gcc`) actively maintains full PA-RISC 1.1 (32-bit) and PA-RISC 2.0 (64-bit) code generation.
* **The Bridge (`rustc_codegen_gcc`):** Rust's official GCC codegen backend (`rustc_codegen_gcc`) swaps out LLVM for `libgccjit`—allowing `rustc` on Apple Silicon to emit real big-endian PA-RISC assembly and link bare-metal ELF payloads.

---

## 2. PA-RISC Architectural & Firmware Quirks (`PDC` / `IODC`)

If you target `qemu-system-hppa` (or a real HP 9000 C3700 Visualize workstation), you are stepping into a completely alien 1990s RISC world:

1. **Segmented Space-Register Addressing (`sr0..sr7`):** PA-RISC uses 32-bit or 64-bit offsets combined with 8 segment registers (`sr0`–`sr7`), plus **branch delay slots** (the instruction immediately *after* a branch executes before the jump takes effect) and **nullification bits** on branches.
2. **Big-Endian Everything:** Like `sparc64`, `powerpc64`, and `mips`, PA-RISC is strictly big-endian (`fb-ui` endian-explicit codecs apply directly).
3. **HP `PDC` (`Processor Dependent Code`) & `IODC` (`I/O Dependent Code`):**
   * HP's pre-UEFI firmware presents the **`BOOT_ADMIN>`** prompt over serial (`9600 8N1`).
   * At boot, firmware populates **`PAGE0`** (physical address `0x0000_0000..0x0000_0800`):
     * `0x0000_0390` (`MEM_PDC`): Physical entry-point address of the firmware **PDC** procedure.
     * `0x0000_03A0` (`MEM_CONS`): Console `IODC` device structure (`HPA` hardware path address + `iodc_io` entry point) used to print characters or read serial keystrokes without writing a UART driver.
     * `0x0000_0380` (`MEM_BOOT`): Boot media `IODC` structure for reading raw sectors from SCSI/CD-ROM.
4. **HP SOM vs. ELF Boot Images:** Real HP-UX boxes boot **SOM** (System Object Model) or **LIF** (Logical Interchange Format) volumes, whereas **`qemu-system-hppa` (SeaBIOS-hppa)** directly boots standard big-endian **32-bit `ELF` (`hppa-unknown-none`)** kernels via `-kernel`!

---

## 3. Cross-Compiler & `rustc_codegen_gcc` Setup (Apple Silicon)

### Step 1: Build `libgccjit` Targeting `hppa-linux-gnu`
Build GCC with `--enable-languages=jit --enable-host-shared` targeting `hppa-linux-gnu` (32-bit PA-RISC 1.1/2.0, matching `qemu-system-hppa`'s default B160L/C3700 32-bit firmware mode):

```sh
# 1. Build binutils for hppa-linux-gnu
../binutils-gdb/configure --target=hppa-linux-gnu --prefix=$HOME/opt/hppa --disable-nls --disable-werror
make -j$(sysctl -n hw.ncpu) && make install

# 2. Build GCC + libgccjit for hppa-linux-gnu
../gcc/configure \
  --target=hppa-linux-gnu \
  --prefix=$HOME/opt/hppa \
  --enable-languages=c,jit \
  --enable-host-shared \
  --disable-bootstrap \
  --disable-libssp \
  --disable-threads \
  --without-headers
make -j$(sysctl -n hw.ncpu) all-gcc && make install-gcc
```

### Step 2: Wire `rustc_codegen_gcc` + Custom Target JSON (`hppa-unknown-none.json`)
Clone `rust-lang/rustc_codegen_gcc`, point it at `$HOME/opt/hppa/lib/libgccjit.dylib`, and pass a custom bare-metal target spec:

```json
{
  "arch": "hppa",
  "data-layout": "E-m:e-p:32:32-i64:64-f128:64-n32-S64",
  "llvm-target": "hppa-unknown-none",
  "target-endian": "big",
  "target-pointer-width": "32",
  "target-c-int-width": "32",
  "os": "none",
  "env": "",
  "vendor": "unknown",
  "linker": "hppa-linux-gnu-ld",
  "linker-flavor": "gnu",
  "panic-strategy": "abort",
  "relocation-model": "static",
  "singlethread": true,
  "executables": true
}
```

### Alternative Escape Hatch (`mrustc`)
If building `libgccjit` fights macOS linker flags, **`mrustc`** transpiles `#![no_std]` Rust (`core`) directly into C99/C11 source, which compiles cleanly with a standard `hppa-linux-gnu-gcc -ffreestanding -nostdlib` cross-compiler.

---

## 4. Minimal PA-RISC Linker Script & Entry (`0x0010_0000`)

SeaBIOS-hppa loads `-kernel` ELF32 binaries into physical RAM (typically at `1 MiB` = `0x0010_0000`) and jumps to `_start` with `PAGE0` populated at `0x0`:

```ld
ENTRY(_start)

SECTIONS {
    . = 0x00100000;

    .text : {
        KEEP(*(.text.boot))
        *(.text .text.*)
    }

    .rodata : ALIGN(16) {
        *(.rodata .rodata.*)
    }

    .data : ALIGN(16) {
        *(.data .data.*)
    }

    .bss : ALIGN(16) {
        __bss_start = .;
        *(.bss .bss.*)
        *(COMMON)
        __bss_end = .;
    }

    . = ALIGN(16);
    . += 0x10000; /* 64 KiB bare-metal stack */
    __stack_top = .;
}
```

### Calling `IODC` Console Output from Bare Metal
To print characters without writing a 16550/Lasi serial driver:
1. Read `MEM_CONS` from `PAGE0` (`0x0000_03A0`).
2. Invoke its `iodc_io` entry point using PA-RISC calling conventions (`%r26` = `HPA`, `%r25` = `ENTRY_IO_COUT` (`3`), `%r24` = `arg2`, `%r23` = buffer physical address, stack arguments for byte count and return status buffer, `%r2` = return link pointer, `%r30` = stack pointer).
3. Or bypass firmware and write directly to the emulated Lasi 16550 UART MMIO register (`0xFFD0_5800` on B160L / `0xF082_3000` on C3700).

---

## 5. QEMU `hppa` Launch Recipe (Homebrew macOS)

```sh
# Boot a bare-metal ELF32 PA-RISC binary under SeaBIOS-hppa PDC firmware
qemu-system-hppa \
  -M B160L -m 256M \
  -kernel target/hppa-unknown-none/release/hppa-app \
  -nographic
```

* **Graphics Mode:** Omit `-nographic` to emulate an **Artist (`Visualize EG`)** framebuffer controller, letting you blit `fb-ui`'s `Canvas` directly into PA-RISC graphics VRAM!
* **Catalog Fits:** **`3-4-tty-wolf-efi`** (over `IODC` serial console) and **`1-3-efi-march-rs`** (software fixed-point raymarcher blitting into Artist VRAM).
