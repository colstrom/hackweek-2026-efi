// src/main.rs

#![forbid(unsafe_code)]
#![no_std]
#![no_main]

mod voronoi_water;

use core::time::Duration;

use uefi::prelude::*;
use uefi::proto::console::gop::BltOp;
use uefi::proto::console::gop::BltRegion;
use uefi::proto::console::gop::GraphicsOutput;
use uefi::runtime::VariableAttributes;
use uefi::runtime::VariableVendor;
use voronoi_water::VoronoiWater;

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

    // Pick a sensible resolution (~800x600) so CPU rendering flies
    let target_mode = gop.modes().find(|m| {
        let (w, h) = m.info().resolution();
        w == 800 && h == 600
    });
    if let Some(mode) = target_mode {
        gop.set_mode(&mode).unwrap();
    }

    let (width, height) = gop.current_mode_info().resolution();
    let mut water = VoronoiWater::new(width, height);

    let mut tick: i32 = 0;

    loop {
        let frame = water.update_and_render(tick);
        gop.blt(BltOp::BufferToVideo {
            buffer: frame,
            src: BltRegion::Full,
            dest: (0, 0),
            dims: (width, height),
        })
        .unwrap();
        tick = tick.wrapping_add(1);

        boot::stall(Duration::from_millis(16)); // ~60 FPS cap
    }
}
