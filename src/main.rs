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

use app::App;
use uefi::prelude::*;

/// Resolution-independent horizontal coordinate space shared by the water shader and pointer state.
pub(crate) const VIRTUAL_WIDTH: usize = 800;

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();
    nvram::disable_boot_timeout();

    App::init().run();

    runtime::reset(runtime::ResetType::SHUTDOWN, Status::SUCCESS, None);
}
