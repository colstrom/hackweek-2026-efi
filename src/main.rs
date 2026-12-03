// src/main.rs

#![forbid(unsafe_code)]
#![no_std]
#![no_main]

extern crate alloc;
mod voronoi_water;

use alloc::vec::Vec;
use core::time::Duration;

use uefi::prelude::*;
use uefi::proto::console::gop::BltOp;
use uefi::proto::console::gop::BltRegion;
use uefi::proto::console::gop::GraphicsOutput;
use uefi::proto::console::text::Key;
use uefi::proto::console::text::ScanCode;
use uefi::runtime::VariableAttributes;
use uefi::runtime::VariableVendor;
use voronoi_water::VoronoiWater;

use crate::voronoi_water::Palette;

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

    let resolution = gop.current_mode_info().resolution();
    let mut mode = modes.iter().position(|m| m.info().resolution() == resolution).unwrap_or(0);

    let (mut width, mut height) = resolution;
    let mut water = VoronoiWater::new(width, height);

    let mut tick: i32 = 0;
    let mut speed: i32 = 1;
    let mut paused = false;
    let mut should_quit = false;

    loop {
        let mut mode_delta: isize = 0;

        system::with_stdin(|stdin| {
            while let Ok(Some(key)) = stdin.read_key() {
                match key {
                    Key::Special(ScanCode::ESCAPE) => should_quit = true,
                    Key::Printable(c) => match char::from(c) {
                        'q' | 'Q' => should_quit = true,
                        ' ' => paused = !paused,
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

        if mode_delta != 0 && !modes.is_empty() {
            let len = modes.len() as isize;
            mode = (mode as isize + mode_delta).rem_euclid(len) as usize;

            {
                let (width, height) = modes[mode].info().resolution();
                log::info!("Switching to mode [{mode}]: {width}x{height}");
            }

            gop.set_mode(&modes[mode]).unwrap();
            (width, height) = gop.current_mode_info().resolution();
            water.resize(width, height);
        }

        if !paused {
            let frame = water.update_and_render(tick);
            gop.blt(BltOp::BufferToVideo {
                buffer: frame,
                src: BltRegion::Full,
                dest: (0, 0),
                dims: (width, height),
            })
            .unwrap();
            tick = tick.wrapping_add(speed);
        }

        boot::stall(Duration::from_millis(16)); // ~60 FPS cap
    }

    runtime::reset(runtime::ResetType::SHUTDOWN, Status::SUCCESS, None);
}
