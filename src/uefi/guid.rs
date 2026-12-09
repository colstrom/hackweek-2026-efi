// src/uefi/guid.rs

use uefi::Guid;

/// Deterministically derive an RFC-9562 `UUIDv8` `Guid` at compile time from a human-readable name.
pub(super) const fn from_name(name: &str) -> Guid {
    const fn fnv1a_64(bytes: &[u8], mut hash: u64) -> u64 {
        let mut i = 0;
        while i < bytes.len() {
            hash ^= bytes[i] as u64;
            hash = hash.wrapping_mul(0x1000_0000_01b3);
            i += 1;
        }
        hash
    }

    let bytes = name.as_bytes();
    let hi = fnv1a_64(bytes, 0xcbf2_9ce4_8422_2325);
    let lo = fnv1a_64(bytes, 0x8422_2325_cbf2_9ce4);

    let mut raw = [0u8; 16];
    let hi_b = hi.to_be_bytes();
    let lo_b = lo.to_be_bytes();
    let mut i = 0;
    while i < 8 {
        raw[i] = hi_b[i];
        raw[i + 8] = lo_b[i];
        i += 1;
    }

    // Stamp RFC-9562 UUID version 8 (0x80) and variant (0b10xx_xxxx)
    raw[6] = (raw[6] & 0x0f) | 0x80;
    raw[8] = (raw[8] & 0x3f) | 0x80;

    Guid::from_bytes(raw)
}
