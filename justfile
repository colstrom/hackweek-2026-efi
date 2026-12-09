#! /usr/bin/env -S just --justfile

set default-list

BREW_PREFIX := env("BREW_PREFIX", shell("brew --prefix"))
QEMU_SHARE := env("QEMU_SHARE", join(BREW_PREFIX, "share", "qemu"))
PACKAGE_NAME := env("PACKAGE_NAME", shell("yq '.package.name' Cargo.toml"))
DESTDIR := env("DESTDIR", "target/dist")

# Shared modern virtual hardware across both architectures
QEMU_COMMON_DEVICES := "\
  -nodefaults \
  -serial stdio \
  -drive id=esp,if=none,format=raw,file=fat:rw:" + DESTDIR + "/esp \
  -device virtio-blk-pci,drive=esp,addr=0x4 \
  -device virtio-gpu-pci,addr=0x5 \
  -device qemu-xhci,addr=0x6 \
  -device usb-kbd \
  -device usb-tablet \
"

check:
    cargo check --lib

check-bin:
    cargo check --bin "{{ PACKAGE_NAME }}" --target aarch64-unknown-uefi
    cargo check --bin "{{ PACKAGE_NAME }}" --target x86_64-unknown-uefi

lint:
    cargo clippy --lib --tests -- -D warnings

lint-bin:
    cargo clippy --bin "{{ PACKAGE_NAME }}" --target aarch64-unknown-uefi -- -D warnings
    cargo clippy --bin "{{ PACKAGE_NAME }}" --target x86_64-unknown-uefi -- -D warnings

lint-intense:
    cargo intense

lint-intense-bin:
    cargo intense-aarch64
    cargo intense-x86_64

format:
    cargo +nightly fmt

test:
    cargo nextest run --lib --tests

build target="aarch64-unknown-uefi":
    cargo build --release --target "{{ target }}"

install-x86_64: (build "x86_64-unknown-uefi")
    install -d "{{ DESTDIR }}/esp/EFI/BOOT"
    test -f "{{ DESTDIR }}/OVMF_VARS.fd" || install "{{ QEMU_SHARE }}/edk2-i386-vars.fd" "{{ DESTDIR }}/OVMF_VARS.fd"
    install "target/x86_64-unknown-uefi/release/{{ PACKAGE_NAME }}.efi" "{{ DESTDIR }}/esp/EFI/BOOT/BOOTX64.EFI"

install-aarch64: (build "aarch64-unknown-uefi")
    install -d "{{ DESTDIR }}/esp/EFI/BOOT"
    test -f "{{ DESTDIR }}/AAVMF_VARS.fd" || install "{{ QEMU_SHARE }}/edk2-arm-vars.fd" "{{ DESTDIR }}/AAVMF_VARS.fd"
    install "target/aarch64-unknown-uefi/release/{{ PACKAGE_NAME }}.efi" "{{ DESTDIR }}/esp/EFI/BOOT/BOOTAA64.EFI"

run-aarch64: install-aarch64
    qemu-system-aarch64 \
      -M virt -accel hvf -cpu host \
      -drive if=pflash,format=raw,readonly=on,file="{{ QEMU_SHARE }}/edk2-aarch64-code.fd" \
      -drive if=pflash,format=raw,file="{{ DESTDIR }}/AAVMF_VARS.fd" \
      {{ QEMU_COMMON_DEVICES }}

run-x86_64: install-x86_64
    qemu-system-x86_64 \
      -M q35 -cpu max \
      -drive if=pflash,format=raw,readonly=on,file="{{ QEMU_SHARE }}/edk2-x86_64-code.fd" \
      -drive if=pflash,format=raw,file="{{ DESTDIR }}/OVMF_VARS.fd" \
      {{ QEMU_COMMON_DEVICES }}

reset-nvram-aarch64:
    install "{{ QEMU_SHARE }}/edk2-arm-vars.fd" "{{ DESTDIR }}/AAVMF_VARS.fd"

reset-nvram-x86_64:
    install "{{ QEMU_SHARE }}/edk2-i386-vars.fd" "{{ DESTDIR }}/OVMF_VARS.fd"
