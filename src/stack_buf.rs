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
        self.buf.get(..self.len).and_then(|s| core::str::from_utf8(s).ok()).unwrap_or("")
    }
}

impl<const N: usize> Write for StackBuf<N> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let bytes = s.as_bytes();
        let avail = N.saturating_sub(self.len);
        let take = bytes.len().min(avail);
        let end = self.len.saturating_add(take);
        if let (Some(dst), Some(src)) = (self.buf.get_mut(self.len..end), bytes.get(..take)) {
            dst.copy_from_slice(src);
            self.len = end;
        }
        if take < bytes.len() { Err(core::fmt::Error) } else { Ok(()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stack_buf_truncates_and_returns_fmt_error_on_overflow() {
        let mut buf = StackBuf::<5>::new();
        assert_eq!(write!(buf, "hello"), Ok(()));
        assert_eq!(buf.as_str(), "hello");

        assert_eq!(write!(buf, "!"), Err(core::fmt::Error));
        assert_eq!(buf.as_str(), "hello");
    }
}
