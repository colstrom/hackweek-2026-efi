// src/device/display.rs

use alloc::vec::Vec;

use uefi::boot;
use uefi::boot::ScopedProtocol;
use uefi::proto::console::gop::BltOp;
use uefi::proto::console::gop::BltPixel;
use uefi::proto::console::gop::BltRegion;
use uefi::proto::console::gop::GraphicsOutput;
use uefi::proto::console::gop::Mode;

use crate::nvram;

/// UEFI Graphics Output Protocol (`GOP`) framebuffer and video-mode controller.
pub(crate) struct Display {
    gop: ScopedProtocol<GraphicsOutput>,
    modes: Vec<Mode>,
    mode_index: usize,
    width: usize,
    height: usize,
    backbuffer: Vec<BltPixel>,
}

impl Display {
    /// Open `GOP`, deduplicate video modes, restore any saved NVRAM resolution, and allocate the backbuffer.
    pub(crate) fn init() -> Self {
        let handle = boot::get_handle_for_protocol::<GraphicsOutput>().unwrap();
        let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle).unwrap();

        let mut modes: Vec<_> = gop.modes().collect();
        modes.sort_by_key(|m| m.info().resolution());
        modes.dedup_by_key(|m| m.info().resolution());

        log::info!("Detected {} GOP modes:", modes.len());
        for (index, mode) in modes.iter().enumerate() {
            let (width, height) = mode.info().resolution();
            log::info!("  [{index}] {width}x{height} ({:?})", mode.info().pixel_format());
        }

        if let Some(saved) = nvram::load_resolution()
            && let Some(idx) = modes.iter().position(|m| m.info().resolution() == saved)
            && gop.current_mode_info().resolution() != saved
        {
            log::info!("Restoring saved resolution [{idx}]: {}x{}", saved.0, saved.1);
            let _ = gop.set_mode(&modes[idx]);
        }

        let (width, height) = gop.current_mode_info().resolution();
        let mode_index = modes.iter().position(|m| m.info().resolution() == (width, height)).unwrap_or(0);
        let backbuffer = alloc::vec![BltPixel::new(0, 0, 0); width * height];

        Self {
            gop,
            modes,
            mode_index,
            width,
            height,
            backbuffer,
        }
    }

    /// Return the active framebuffer `(width, height)` in pixels.
    pub(crate) fn resolution(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    /// Borrow the mutable CPU backbuffer for software rendering.
    pub(crate) fn backbuffer_mut(&mut self) -> &mut [BltPixel] {
        &mut self.backbuffer
    }

    /// Switch to the video mode offset by `delta`, persisting the new resolution to NVRAM.
    pub(crate) fn step_mode(&mut self, delta: isize) -> bool {
        if delta == 0 || self.modes.is_empty() {
            return false;
        }

        let len = self.modes.len() as isize;
        self.mode_index = (self.mode_index as isize + delta).rem_euclid(len) as usize;

        let (target_w, target_h) = self.modes[self.mode_index].info().resolution();
        log::info!("Switching to mode [{}]: {target_w}x{target_h}", self.mode_index);

        self.gop.set_mode(&self.modes[self.mode_index]).unwrap();
        (self.width, self.height) = self.gop.current_mode_info().resolution();
        nvram::save_resolution(self.width, self.height);
        self.backbuffer.resize(self.width * self.height, BltPixel::new(0, 0, 0));
        true
    }

    /// Blit the rendered backbuffer to the UEFI display surface.
    pub(crate) fn present(&mut self) {
        self.gop
            .blt(BltOp::BufferToVideo {
                buffer: &self.backbuffer,
                src: BltRegion::Full,
                dest: (0, 0),
                dims: (self.width, self.height),
            })
            .unwrap();
    }
}
