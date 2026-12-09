// src/uefi/nvram.rs

use core::mem::size_of;

use bytemuck::Pod;
use bytemuck::Zeroable;
use hackweek_2026_efi::geom::ScreenSize;
use uefi::cstr16;
use uefi::runtime;
use uefi::runtime::VariableAttributes;
use uefi::runtime::VariableVendor;

use super::guid;

const APP_VENDOR: VariableVendor = VariableVendor(guid::from_name(env!("CARGO_PKG_NAME")));
const NV_ATTRS: VariableAttributes = VariableAttributes::from_bits_truncate(
    VariableAttributes::BOOTSERVICE_ACCESS.bits() | VariableAttributes::RUNTIME_ACCESS.bits() | VariableAttributes::NON_VOLATILE.bits(),
);

#[repr(C)]
#[derive(Clone, Copy, Default, Pod, Zeroable)]
struct SavedResolution {
    width: u32,
    height: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Pod, Zeroable)]
struct SavedInvertScroll {
    inverted: u8,
}

/// Persist a 0-second boot timeout so future boots skip the firmware splash delay.
pub(crate) fn disable_boot_timeout() {
    let _ = runtime::set_variable(cstr16!("Timeout"), &VariableVendor::GLOBAL_VARIABLE, NV_ATTRS, &0u16.to_le_bytes());
}

/// Load the previously saved screen resolution from UEFI NVRAM, if present.
pub(crate) fn load_resolution() -> Option<ScreenSize> {
    let mut buf = [0u8; size_of::<SavedResolution>()];
    let (data, _) = runtime::get_variable(cstr16!("PreferredResolution"), &APP_VENDOR, &mut buf).ok()?;
    let saved: &SavedResolution = bytemuck::try_from_bytes(data).ok()?;
    (saved.width > 0 && saved.height > 0).then(|| ScreenSize::new(saved.width as usize, saved.height as usize))
}

/// Persist the chosen screen resolution to UEFI NVRAM.
pub(crate) fn save_resolution(size: ScreenSize) {
    let saved = SavedResolution {
        width: size.width as u32,
        height: size.height as u32,
    };
    let _ = runtime::set_variable(cstr16!("PreferredResolution"), &APP_VENDOR, NV_ATTRS, bytemuck::bytes_of(&saved));
}

/// Load whether scroll-wheel polarity is inverted from UEFI NVRAM (defaults to `false`).
pub(crate) fn load_invert_scroll() -> bool {
    let mut buf = [0u8; size_of::<SavedInvertScroll>()];
    runtime::get_variable(cstr16!("InvertScroll"), &APP_VENDOR, &mut buf)
        .ok()
        .and_then(|(data, _)| bytemuck::try_from_bytes::<SavedInvertScroll>(data).ok())
        .is_some_and(|s| s.inverted == 1)
}

/// Persist the scroll-wheel inversion preference to UEFI NVRAM.
pub(crate) fn save_invert_scroll(invert: bool) {
    let saved = SavedInvertScroll {
        inverted: u8::from(invert),
    };
    let _ = runtime::set_variable(cstr16!("InvertScroll"), &APP_VENDOR, NV_ATTRS, bytemuck::bytes_of(&saved));
}
