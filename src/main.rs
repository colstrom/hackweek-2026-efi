// src/main.rs

#![deny(unsafe_code)]
#![no_std]
#![no_main]

extern crate alloc;
mod hud;
mod nvram;
mod stack_buf;
mod tablet;
mod voronoi_water;

use alloc::vec::Vec;
use core::fmt::Write;
use core::time::Duration;

use stack_buf::StackBuf;
use tablet::PointerState;
use tablet::UsbTablet;
use uefi::prelude::*;
use uefi::proto::console::gop::BltOp;
use uefi::proto::console::gop::BltPixel;
use uefi::proto::console::gop::BltRegion;
use uefi::proto::console::gop::GraphicsOutput;
use uefi::proto::console::text::Key;
use uefi::proto::console::text::ScanCode;
use voronoi_water::Palette;
use voronoi_water::VoronoiWater;

pub(crate) const VIRTUAL_WIDTH: usize = 800;

#[cfg(target_arch = "aarch64")]
const TARGET_ARCH: &str = "aarch64";
#[cfg(target_arch = "x86_64")]
const TARGET_ARCH: &str = "x86_64";
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
const TARGET_ARCH: &str = "unknown";

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();
    nvram::disable_boot_timeout();

    let uefi_revision = system::uefi_revision();
    let firmware_vendor = system::firmware_vendor();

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

    // Restore saved resolution from NVRAM if available
    if let Some(saved) = nvram::load_resolution()
        && let Some(idx) = modes.iter().position(|m| m.info().resolution() == saved)
        && gop.current_mode_info().resolution() != saved
    {
        log::info!("Restoring saved resolution [{idx}]: {}x{}", saved.0, saved.1);
        let _ = gop.set_mode(&modes[idx]);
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
            if pointer.wheel_delta != 0 {
                water.adjust_seed_count(pointer.wheel_delta as isize * 2);
            }
            if pointer.left_clicked {
                water.spawn_seed(pointer.vx, pointer.vy);
            }
            if pointer.right_clicked {
                water.shockwave(pointer.vx, pointer.vy);
            }
            water.hover_wake(pointer.vx, pointer.vy);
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
            nvram::save_resolution(width, height);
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
                let mut top = StackBuf::<96>::new();
                let state = if paused { "PAUSED" } else { "RUN" };
                let _ = write!(
                    top,
                    "{}x{} | {:?} | SEEDS:{} | SPD:{} | {} | [H] HUD",
                    width,
                    height,
                    water.palette(),
                    water.seed_count(),
                    speed,
                    state,
                );
                hud::draw_top_banner(&mut backbuffer, width, height, top.as_str());

                let mut bottom = StackBuf::<112>::new();
                let _ = write!(
                    bottom,
                    "{} | UEFI {}.{} ({}) | LMB:SPAWN RMB:WAVE WHEEL:SEEDS",
                    TARGET_ARCH,
                    uefi_revision.major(),
                    uefi_revision.minor(),
                    firmware_vendor,
                );
                hud::draw_bottom_banner(&mut backbuffer, width, height, bottom.as_str());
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
