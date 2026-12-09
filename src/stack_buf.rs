// src/stack_buf.rs

use core::fmt::Write;

/// Fixed-capacity stack string buffer implementing `core::fmt::Write` without heap allocation.
#[derive(Debug)]
pub struct StackBuf<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> Default for StackBuf<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> StackBuf<N> {
    /// Create an empty stack buffer.
    pub const fn new() -> Self {
        Self { buf: [0; N], len: 0 }
    }

    /// View the written UTF-8 bytes as a string slice.
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

impl<const N: usize> Write for StackBuf<N> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let bytes = s.as_bytes();
        let avail = N - self.len;
        let take = bytes.len().min(avail);
        self.buf[self.len..self.len + take].copy_from_slice(&bytes[..take]);
        self.len += take;
        if take < bytes.len() { Err(core::fmt::Error) } else { Ok(()) }
    }
}
