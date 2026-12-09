// src/uefi/display.rs

use alloc::vec::Vec;

use hackweek_2026_efi::geom::ScreenSize;
use hackweek_2026_efi::gfx::Canvas;
use hackweek_2026_efi::gfx::Pixel;
use thiserror::Error;
use uefi::boot;
use uefi::boot::ScopedProtocol;
use uefi::proto::console::gop::BltOp;
use uefi::proto::console::gop::BltPixel;
use uefi::proto::console::gop::BltRegion;
use uefi::proto::console::gop::GraphicsOutput;
use uefi::proto::console::gop::Mode;

use super::nvram;

#[derive(Debug, Error)]
pub(crate) enum DisplayError {
    #[error("GOP protocol handle unavailable: {0:?}")]
    Unavailable(uefi::Error),
    #[error("failed to switch GOP video mode: {0:?}")]
    ModeSwitch(uefi::Error),
    #[error("GOP framebuffer blt failed: {0:?}")]
    Blt(uefi::Error),
}

/// UEFI Graphics Output Protocol (`GOP`) framebuffer and video-mode controller.
pub(crate) struct Display {
    gop: ScopedProtocol<GraphicsOutput>,
    modes: Vec<Mode>,
    mode_index: usize,
    size: ScreenSize,
    backbuffer: Vec<BltPixel>,
}

impl Display {
    /// Open `GOP`, deduplicate video modes, restore any saved NVRAM resolution, and allocate the backbuffer.
    pub(crate) fn init() -> Result<Self, DisplayError> {
        let handle = boot::get_handle_for_protocol::<GraphicsOutput>().map_err(DisplayError::Unavailable)?;
        let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle).map_err(DisplayError::Unavailable)?;

        let mut modes: Vec<_> = gop.modes().collect();
        modes.sort_by_key(|m| m.info().resolution());
        modes.dedup_by_key(|m| m.info().resolution());

        log::info!("Detected {} GOP modes:", modes.len());
        for (index, mode) in modes.iter().enumerate() {
            let (width, height) = mode.info().resolution();
            log::info!("  [{index}] {width}x{height} ({:?})", mode.info().pixel_format());
        }

        if let Some(saved) = nvram::load_resolution()
            && let Some(idx) = modes.iter().position(|m| m.info().resolution() == (saved.width(), saved.height()))
            && gop.current_mode_info().resolution() != (saved.width(), saved.height())
        {
            log::info!("Restoring saved resolution [{idx}]: {}x{}", saved.width(), saved.height());
            let _ = gop.set_mode(&modes[idx]);
        }

        let (width, height) = gop.current_mode_info().resolution();
        let size = ScreenSize::new_clamped(width, height);
        let mode_index = modes.iter().position(|m| m.info().resolution() == (width, height)).unwrap_or(0);
        let backbuffer = alloc::vec![BltPixel::new(0, 0, 0); size.width() * size.height()];

        Ok(Self {
            gop,
            modes,
            mode_index,
            size,
            backbuffer,
        })
    }

    pub(crate) const fn size(&self) -> ScreenSize {
        self.size
    }

    /// Borrow the CPU backbuffer as a platform-agnostic `Canvas`.
    #[expect(unsafe_code, reason = "reinterprets BGRX BltPixel slice as layout-identical Pixel slice")]
    pub(crate) fn canvas(&mut self) -> Canvas<'_> {
        // SAFETY: `BltPixel` and `Pixel` share identical 4-byte `BGRX` layout (`size_of == 4`, `align_of == 1`).
        let pixels: &mut [Pixel] =
            unsafe { core::slice::from_raw_parts_mut(self.backbuffer.as_mut_ptr().cast::<Pixel>(), self.backbuffer.len()) };
        Canvas::new(pixels, self.size)
    }

    /// Switch to the video mode offset by `delta`, persisting the new resolution to NVRAM.
    pub(crate) fn step_mode(&mut self, delta: isize) -> Result<bool, DisplayError> {
        if delta == 0 || self.modes.is_empty() {
            return Ok(false);
        }

        let len = self.modes.len() as isize;
        self.mode_index = (self.mode_index as isize + delta).rem_euclid(len) as usize;

        let (target_w, target_h) = self.modes[self.mode_index].info().resolution();
        log::info!("Switching to mode [{}]: {target_w}x{target_h}", self.mode_index);

        self.gop.set_mode(&self.modes[self.mode_index]).map_err(DisplayError::ModeSwitch)?;
        let (width, height) = self.gop.current_mode_info().resolution();
        self.size = ScreenSize::new_clamped(width, height);
        nvram::save_resolution(self.size);
        self.backbuffer
            .resize(self.size.width() * self.size.height(), BltPixel::new(0, 0, 0));
        Ok(true)
    }

    /// Blit the rendered backbuffer to the UEFI display surface.
    pub(crate) fn present(&mut self) -> Result<(), DisplayError> {
        self.gop
            .blt(BltOp::BufferToVideo {
                buffer: &self.backbuffer,
                src: BltRegion::Full,
                dest: (0, 0),
                dims: (self.size.width(), self.size.height()),
            })
            .map_err(DisplayError::Blt)
    }
}
