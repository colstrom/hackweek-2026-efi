// src/uefi.rs

pub(crate) mod clock;
pub(crate) mod display;
mod guid;
pub(crate) mod keyboard;
pub(crate) mod nvram;
pub(crate) mod tablet;

use core::fmt::Write;

use hackweek_2026_efi::geom::ScreenSize;
use hackweek_2026_efi::stack_buf::StackBuf;
use uefi::system;

#[cfg(target_arch = "aarch64")]
const TARGET_ARCH: &str = "aarch64";
#[cfg(target_arch = "x86_64")]
const TARGET_ARCH: &str = "x86_64";
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
const TARGET_ARCH: &str = "unknown";

/// Format the bottom-left firmware telemetry string outside the platform-agnostic `hud` crate.
pub(crate) fn format_platform_banner(buf: &mut StackBuf<112>, size: ScreenSize) {
    let rev = system::uefi_revision();
    let vendor = system::firmware_vendor();
    let _ = write!(
        buf,
        "{} | UEFI {}.{} ({}) | {}x{}",
        TARGET_ARCH,
        rev.major(),
        rev.minor(),
        vendor,
        size.width(),
        size.height(),
    );
}
