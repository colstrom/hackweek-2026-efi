// src/main.rs

#![deny(unsafe_code)]
#![no_std]
#![no_main]

extern crate alloc;
mod uefi;

use ::uefi::prelude::*;
use hackweek_2026_efi::input::HostCommand;
use hackweek_2026_efi::session::FrameTelemetry;
use hackweek_2026_efi::session::Session;
use hackweek_2026_efi::stack_buf::StackBuf;

use crate::uefi::clock::FrameCap;
use crate::uefi::clock::FrameClock;
use crate::uefi::display::Display;
use crate::uefi::keyboard;
use crate::uefi::nvram;
use crate::uefi::tablet::UsbTablet;

struct App {
    display: Display,
    clock: FrameClock,
    frame_cap: FrameCap,
    tablet: Option<UsbTablet>,
    session: Session,
    should_quit: bool,
}

impl App {
    fn init() -> Self {
        let display = Display::init().expect("failed to initialize GOP display");
        let session = Session::new(display.size(), nvram::load_invert_scroll());

        Self {
            display,
            clock: FrameClock::init(),
            frame_cap: FrameCap::default(),
            tablet: UsbTablet::claim(),
            session,
            should_quit: false,
        }
    }

    fn run(&mut self) {
        loop {
            let mut dirty = false;

            keyboard::poll(|cmd| {
                dirty = true;
                let was_rave = self.session.is_rave();
                if let Some(host_cmd) = self.session.handle_command(cmd) {
                    self.execute_host(host_cmd);
                }
                if !was_rave && self.session.is_rave() {
                    log::info!("THE SYSTEM IS DOWN!");
                }
            });
            if self.should_quit {
                break;
            }

            if let Some(event) = self.tablet.as_ref().and_then(UsbTablet::poll) {
                dirty = true;
                if let Some(host_cmd) = self.session.handle_pointer(event) {
                    self.execute_host(host_cmd);
                }
            }

            if self.session.tick() {
                dirty = true;
            }
            if dirty {
                self.render();
            }
            self.clock.pace(self.frame_cap);
        }
    }

    fn execute_host(&mut self, cmd: HostCommand) {
        match cmd {
            HostCommand::Quit => self.should_quit = true,
            HostCommand::CycleFrameCap => self.frame_cap = self.frame_cap.next(),
            HostCommand::PersistInvertScroll(invert) => nvram::save_invert_scroll(invert),
            HostCommand::StepResolution(delta) => {
                if self.display.step_mode(delta).unwrap_or(false) {
                    self.session.resize(self.display.size());
                }
            }
        }
    }

    fn render(&mut self) {
        let metrics = self.clock.metrics(self.frame_cap);
        let mut banner = StackBuf::<112>::new();
        uefi::format_platform_banner(&mut banner, self.display.size());

        let telemetry = FrameTelemetry {
            fps: metrics.fps,
            target_fps: metrics.target_fps,
            work_tenths_ms: metrics.work_tenths_ms,
            platform_banner: banner.as_str(),
        };

        let mut canvas = self.display.canvas();
        self.session.render(&mut canvas, &telemetry);
        let _ = self.display.present();
    }
}

#[entry]
fn main() -> Status {
    ::uefi::helpers::init().expect("failed to initialize UEFI helpers");
    nvram::disable_boot_timeout();

    App::init().run();

    ::uefi::runtime::reset(::uefi::runtime::ResetType::SHUTDOWN, Status::SUCCESS, None);
}
