// src/nvram.rs

mod guid;

use uefi::cstr16;
use uefi::runtime;
use uefi::runtime::VariableAttributes;
use uefi::runtime::VariableVendor;

const APP_VENDOR: VariableVendor = VariableVendor(guid::from_name(env!("CARGO_PKG_NAME")));
const NV_ATTRS: VariableAttributes = VariableAttributes::from_bits_truncate(
    VariableAttributes::BOOTSERVICE_ACCESS.bits() | VariableAttributes::RUNTIME_ACCESS.bits() | VariableAttributes::NON_VOLATILE.bits(),
);

/// Persist a 0-second boot timeout so future boots skip the firmware splash delay.
pub(crate) fn disable_boot_timeout() {
    let _ = runtime::set_variable(cstr16!("Timeout"), &VariableVendor::GLOBAL_VARIABLE, NV_ATTRS, &0u16.to_le_bytes());
}

/// Load the previously saved `(width, height)` resolution from UEFI NVRAM, if present.
pub(crate) fn load_resolution() -> Option<(usize, usize)> {
    let mut buf = [0u8; 8];
    let (data, _) = runtime::get_variable(cstr16!("PreferredResolution"), &APP_VENDOR, &mut buf).ok()?;
    if data.len() != 8 {
        return None;
    }
    let width = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;
    let height = u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as usize;
    (width > 0 && height > 0).then_some((width, height))
}

/// Persist the chosen `(width, height)` resolution to UEFI NVRAM.
pub(crate) fn save_resolution(width: usize, height: usize) {
    let mut buf = [0u8; 8];
    buf[..4].copy_from_slice(&(width as u32).to_le_bytes());
    buf[4..].copy_from_slice(&(height as u32).to_le_bytes());
    let _ = runtime::set_variable(cstr16!("PreferredResolution"), &APP_VENDOR, NV_ATTRS, &buf);
}

/// Load whether scroll-wheel polarity is inverted from UEFI NVRAM (defaults to `false`).
pub(crate) fn load_invert_scroll() -> bool {
    let mut buf = [0u8; 1];
    runtime::get_variable(cstr16!("InvertScroll"), &APP_VENDOR, &mut buf)
        .map(|(data, _)| data.first().copied() == Some(1))
        .unwrap_or(false)
}

/// Persist the scroll-wheel inversion preference to UEFI NVRAM.
pub(crate) fn save_invert_scroll(invert: bool) {
    let buf = [u8::from(invert)];
    let _ = runtime::set_variable(cstr16!("InvertScroll"), &APP_VENDOR, NV_ATTRS, &buf);
}
