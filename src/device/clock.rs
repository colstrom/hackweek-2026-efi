// src/device/clock.rs

use core::time::Duration;

use uefi::boot;

#[allow(unsafe_code)]
fn read_counter() -> u64 {
    #[cfg(target_arch = "aarch64")]
    unsafe {
        let count: u64;
        core::arch::asm!("mrs {}, cntvct_el0", out(reg) count, options(nomem, nostack, preserves_flags));
        count
    }
    #[cfg(target_arch = "x86_64")]
    unsafe {
        core::arch::x86_64::_rdtsc()
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    {
        0
    }
}

fn counter_freq_hz() -> u64 {
    #[cfg(target_arch = "aarch64")]
    #[allow(unsafe_code)]
    unsafe {
        let freq: u64;
        core::arch::asm!("mrs {}, cntfrq_el0", out(reg) freq, options(nomem, nostack, preserves_flags));
        freq.max(1)
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        // Calibrate TSC over a 10ms firmware stall on architectures without an architectural frequency register.
        let t0 = read_counter();
        boot::stall(Duration::from_millis(10));
        let t1 = read_counter();
        t1.saturating_sub(t0).saturating_mul(100).max(1)
    }
}

pub(crate) struct FrameClock {
    freq_hz: u64,
    frame_start: u64,
    work_us: u64,
    total_us: u64,
}

impl FrameClock {
    pub(crate) fn init() -> Self {
        let freq_hz = counter_freq_hz();
        log::info!("Hardware cycle counter calibrated at {} Hz", freq_hz);
        Self {
            freq_hz,
            frame_start: read_counter(),
            work_us: 2_000,
            total_us: 16_667,
        }
    }

    fn elapsed_us_since(&self, start: u64) -> u64 {
        let ticks = read_counter().wrapping_sub(start);
        ((ticks as u128 * 1_000_000) / self.freq_hz as u128) as u64
    }

    /// Sleep only the remaining budget to hit `target_fps`, accounting for EDK2's ~10ms timer granularity.
    pub(crate) fn pace(&mut self, target_fps: u64) {
        let target_us = 1_000_000 / target_fps.max(1);
        let work = self.elapsed_us_since(self.frame_start);
        self.work_us = (self.work_us * 7 + work) / 8;

        // Leave a 2ms margin so EDK2 timer tick rounding doesn't push past the 16.6ms deadline.
        let budget = target_us.saturating_sub(work + 2_000);
        if budget >= 1_000 {
            boot::stall(Duration::from_micros(budget));
        }
        while self.elapsed_us_since(self.frame_start) < target_us {
            core::hint::spin_loop();
        }

        let now = read_counter();
        let total = ((now.wrapping_sub(self.frame_start) as u128 * 1_000_000) / self.freq_hz as u128) as u64;
        self.frame_start = now;
        if total > 0 && total < 2_000_000 {
            self.total_us = (self.total_us * 7 + total) / 8;
        }
    }

    pub(crate) fn fps(&self) -> u32 {
        (1_000_000 / self.total_us.max(1)) as u32
    }

    /// Smoothed active render/simulation time per frame in tenths of a millisecond (e.g. `18` = `1.8ms`).
    pub(crate) fn work_tenths_ms(&self) -> u32 {
        ((self.work_us + 50) / 100) as u32
    }
}
