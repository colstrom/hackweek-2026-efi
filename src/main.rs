// src/main.rs

#![deny(unsafe_code)]
#![no_std]
#![no_main]

extern crate alloc;
mod app;
mod device;
mod hud;
mod nvram;
mod stack_buf;
mod voronoi_water;

use core::fmt::Write;
use core::time::Duration;

use app::action::Action;
use device::display::Display;
use device::keyboard;
use device::tablet::PointerState;
use device::tablet::UsbTablet;
use stack_buf::StackBuf;
use uefi::prelude::*;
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

    let mut display = Display::init();
    let tablet = UsbTablet::claim();

    let (mut width, mut height) = display.resolution();
    let mut water = VoronoiWater::new(width, height);

    let mut tick: i32 = 0;
    let mut speed: i32 = 1;
    let mut paused = false;
    let mut show_hud = true;
    let mut should_quit = false;
    let mut pointer = PointerState::default();

    loop {
        let mut dirty = !paused;

        keyboard::poll(|action| {
            dirty = true;
            match action {
                Action::Quit => should_quit = true,
                Action::TogglePause => paused = !paused,
                Action::ToggleHud => show_hud = !show_hud,
                Action::AdjustSpeed(delta) => speed = (speed + delta).clamp(0, 8),
                Action::StepMode(delta) => {
                    if display.step_mode(delta) {
                        (width, height) = display.resolution();
                        water.resize(width, height);
                        pointer.rescale(width, height);
                    }
                }
                Action::SetPalette(palette) => water.set_palette(palette),
                Action::CyclePalette => {
                    let next = water.cycle_palette();
                    log::info!("Palette: {next:?}");
                }
                Action::AdjustSeeds(delta) => {
                    let count = water.adjust_seed_count(delta);
                    log::info!("Seeds: {count}");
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

        if !paused {
            water.step();
            tick = tick.wrapping_add(speed);
        }

        if dirty {
            let backbuffer = display.backbuffer_mut();
            water.render(backbuffer, tick);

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
                hud::draw_top_banner(backbuffer, width, height, top.as_str());

                let mut bottom = StackBuf::<112>::new();
                let _ = write!(
                    bottom,
                    "{} | UEFI {}.{} ({}) | LMB:SPAWN RMB:WAVE WHEEL:SEEDS",
                    TARGET_ARCH,
                    uefi_revision.major(),
                    uefi_revision.minor(),
                    firmware_vendor,
                );
                hud::draw_bottom_banner(backbuffer, width, height, bottom.as_str());
            }

            if pointer.visible {
                hud::draw_cursor(
                    backbuffer,
                    width,
                    height,
                    pointer.px,
                    pointer.py,
                    pointer.left_down,
                    pointer.right_down,
                );
            }

            display.present();
        }

        boot::stall(Duration::from_millis(16)); // ~60 FPS cap
    }

    runtime::reset(runtime::ResetType::SHUTDOWN, Status::SUCCESS, None);
}
