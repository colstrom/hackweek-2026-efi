// src/main.rs

#![deny(unsafe_code)]
#![no_std]
#![no_main]

extern crate alloc;
mod hud;
mod tablet;
mod voronoi_water;

use alloc::vec::Vec;
use core::fmt::Write;
use core::time::Duration;

use tablet::PointerState;
use tablet::UsbTablet;
use uefi::prelude::*;
use uefi::proto::console::gop::BltOp;
use uefi::proto::console::gop::BltPixel;
use uefi::proto::console::gop::BltRegion;
use uefi::proto::console::gop::GraphicsOutput;
use uefi::proto::console::text::Key;
use uefi::proto::console::text::ScanCode;
use uefi::runtime::VariableAttributes;
use uefi::runtime::VariableVendor;
use voronoi_water::VoronoiWater;

use crate::voronoi_water::Palette;

struct StackBuf<const N: usize> {
    buf: [u8; N],
    len: usize,
}

impl<const N: usize> StackBuf<N> {
    fn new() -> Self {
        Self { buf: [0; N], len: 0 }
    }

    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or("")
    }
}

impl<const N: usize> Write for StackBuf<N> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let bytes = s.as_bytes();
        let take = bytes.len().min(N - self.len);
        self.buf[self.len..self.len + take].copy_from_slice(&bytes[..take]);
        self.len += take;
        Ok(())
    }
}

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    // Persist 0-second boot timeout so future runs skip the TianoCore splash delay
    let _ = runtime::set_variable(
        cstr16!("Timeout"),
        &VariableVendor::GLOBAL_VARIABLE,
        VariableAttributes::BOOTSERVICE_ACCESS | VariableAttributes::RUNTIME_ACCESS | VariableAttributes::NON_VOLATILE,
        &0u16.to_le_bytes(),
    );

    // Locate Graphics Output Protocol (GOP)
    let gop_handle = boot::get_handle_for_protocol::<GraphicsOutput>().unwrap();
    let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(gop_handle).unwrap();

    // Collect available modes (sorted and deduplicated by resolution)
    let mut modes: Vec<_> = gop.modes().collect();
    modes.sort_by_key(|m| m.info().resolution());
    modes.dedup_by_key(|m| m.info().resolution());

    log::info!("Detected {} GOP modes:", modes.len());
    for (index, mode) in modes.iter().enumerate() {
        let (width, height) = mode.info().resolution();
        log::info!("  [{index}] {width}x{height} ({:?})", mode.info().pixel_format());
    }

    let tablet = UsbTablet::claim();

    let resolution = gop.current_mode_info().resolution();
    let mut mode = modes.iter().position(|m| m.info().resolution() == resolution).unwrap_or(0);

    let (mut width, mut height) = resolution;
    let mut backbuffer = alloc::vec![BltPixel::new(0, 0, 0); width * height];
    let mut water = VoronoiWater::new(width, height);

    let mut tick: i32 = 0;
    let mut speed: i32 = 1;
    let mut paused = false;
    let mut show_hud = true;
    let mut should_quit = false;
    let mut pointer = PointerState::default();

    loop {
        let mut mode_delta: isize = 0;
        let mut dirty = !paused;

        system::with_stdin(|stdin| {
            while let Ok(Some(key)) = stdin.read_key() {
                dirty = true;
                match key {
                    Key::Special(ScanCode::ESCAPE) => should_quit = true,
                    Key::Printable(c) => match char::from(c) {
                        'q' | 'Q' => should_quit = true,
                        ' ' => paused = !paused,
                        'h' | 'H' => show_hud = !show_hud,
                        '+' | '=' => speed = (speed + 1).min(8),
                        '-' => speed = (speed - 1).max(0),
                        ']' => mode_delta += 1,
                        '[' => mode_delta -= 1,
                        '1' => water.set_palette(Palette::Ocean),
                        '2' => water.set_palette(Palette::Lava),
                        '3' => water.set_palette(Palette::Emerald),
                        '4' => water.set_palette(Palette::Monochrome),
                        'p' | 'P' => {
                            let next = water.cycle_palette();
                            log::info!("Palette: {next:?}");
                        }
                        ',' | '<' => {
                            let count = water.adjust_seed_count(-4);
                            log::info!("Seeds: {count}");
                        }
                        '.' | '>' => {
                            let count = water.adjust_seed_count(4);
                            log::info!("Seeds: {count}");
                        }
                        _ => {}
                    },
                    _ => {}
                }
            }
        });

        if should_quit {
            break;
        }

        if let Some(tab) = tablet.as_ref()
            && tab.update(&mut pointer, width, height)
        {
            dirty = true;
        }

        if mode_delta != 0 && !modes.is_empty() {
            let len = modes.len() as isize;
            mode = (mode as isize + mode_delta).rem_euclid(len) as usize;

            {
                let (width, height) = modes[mode].info().resolution();
                log::info!("Switching to mode [{mode}]: {width}x{height}");
            }

            gop.set_mode(&modes[mode]).unwrap();
            (width, height) = gop.current_mode_info().resolution();
            backbuffer.resize(width * height, BltPixel::new(0, 0, 0));
            water.resize(width, height);
            pointer.rescale(width, height);
            dirty = true;
        }

        if !paused {
            water.step();
            tick = tick.wrapping_add(speed);
        }

        if dirty {
            water.render(&mut backbuffer, tick);

            if show_hud {
                let mut line = StackBuf::<96>::new();
                let state = if paused { "PAUSED" } else { "RUN" };
                let _ = write!(
                    line,
                    "{}x{} | {:?} | SEEDS:{} | SPD:{} | {} | [H] HUD",
                    width,
                    height,
                    water.palette(),
                    water.seed_count(),
                    speed,
                    state,
                );
                hud::draw_banner(&mut backbuffer, width, height, line.as_str());
            }

            if pointer.visible {
                hud::draw_cursor(
                    &mut backbuffer,
                    width,
                    height,
                    pointer.px,
                    pointer.py,
                    pointer.left_down,
                    pointer.right_down,
                );
            }

            gop.blt(BltOp::BufferToVideo {
                buffer: &backbuffer,
                src: BltRegion::Full,
                dest: (0, 0),
                dims: (width, height),
            })
            .unwrap();
        }

        boot::stall(Duration::from_millis(16)); // ~60 FPS cap
    }

    runtime::reset(runtime::ResetType::SHUTDOWN, Status::SUCCESS, None);
}
