// src/main.rs

#![deny(unsafe_code)]
#![no_std]
#![no_main]

extern crate alloc;
mod pointer_dispatch;
mod uefi;

use ::uefi::prelude::*;
use hackweek_2026_efi::geom::Viewport;
use hackweek_2026_efi::hud;
use hackweek_2026_efi::hud::CursorRenderState;
use hackweek_2026_efi::hud::HudState;
use hackweek_2026_efi::input::Action;
use hackweek_2026_efi::input::LightSwitch;
use hackweek_2026_efi::input::Pointer;
use hackweek_2026_efi::input::PointerTool;
use hackweek_2026_efi::stack_buf::StackBuf;
use hackweek_2026_efi::water::WaterSim;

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
    pointer: Pointer,
    viewport: Viewport,
    water: WaterSim,
    lights: LightSwitch,
    tool: PointerTool,
    step_count: u32,
    show_hud: bool,
    show_help: bool,
    invert_scroll: bool,
    should_quit: bool,
}

impl App {
    fn init() -> Self {
        let display = Display::init().expect("failed to initialize GOP display");
        let viewport = Viewport::new(display.size());

        Self {
            display,
            clock: FrameClock::init(),
            frame_cap: FrameCap::default(),
            tablet: UsbTablet::claim(),
            pointer: Pointer::default(),
            viewport,
            water: WaterSim::new(viewport),
            lights: LightSwitch::default(),
            tool: PointerTool::default(),
            step_count: 0,
            show_hud: true,
            show_help: false,
            invert_scroll: nvram::load_invert_scroll(),
            should_quit: false,
        }
    }

    fn run(&mut self) {
        loop {
            let mut dirty = false;

            keyboard::poll(|action| {
                dirty = true;
                self.apply(action);
            });
            if self.should_quit {
                break;
            }
            if self.poll_pointer() {
                dirty = true;
            }

            self.lights.tick();
            if self.water.advance(self.lights.is_rave()) {
                dirty = true;
            }
            self.step_count = self.step_count.wrapping_add(1);

            if dirty {
                self.render();
            }
            self.clock.pace(self.frame_cap);
        }
    }

    fn apply(&mut self, action: Action) {
        match action {
            Action::Quit => self.should_quit = true,
            Action::Escape if self.show_help => self.show_help = false,
            Action::Escape => self.should_quit = true,
            Action::Reset => {
                self.water.reset();
                self.lights.reset();
            }
            Action::TogglePause => self.water.toggle_pause(),
            Action::ToggleHud => self.show_hud = !self.show_hud,
            Action::ToggleHelp => self.show_help = !self.show_help,
            Action::ToggleShaderMode => {
                self.water.toggle_mode();
            }
            Action::TogglePointerMode => {
                self.tool = self.tool.next();
                if self.tool != PointerTool::Grab && self.water.is_grabbing() {
                    self.water.release_grabbed(Default::default());
                }
            }
            Action::ToggleLights => {
                if self.lights.toggle() {
                    log::info!("THE SYSTEM IS DOWN!");
                } else if !self.lights.is_rave() {
                    self.water.set_lights(self.lights.is_on());
                }
            }
            Action::ToggleRave => {
                self.lights.toggle_rave();
                if !self.lights.is_rave() {
                    self.water.set_lights(self.lights.is_on());
                }
            }
            Action::ToggleInvertScroll => {
                self.invert_scroll = !self.invert_scroll;
                nvram::save_invert_scroll(self.invert_scroll);
            }
            Action::AdjustSpeed(delta) => self.water.adjust_speed(delta),
            Action::StepMode(delta) => {
                let old_size = self.display.size();
                if self.display.step_mode(delta).unwrap_or(false) {
                    let new_size = self.display.size();
                    self.viewport = Viewport::new(new_size);
                    self.water.resize(self.viewport);
                    self.pointer.resize(old_size, new_size);
                }
            }
            Action::SetPalette(palette) => self.water.set_palette(palette),
            Action::CyclePalette => {
                self.water.cycle_palette();
            }
            Action::AdjustSeeds(delta) => {
                self.water.adjust_seed_count(delta);
            }
            Action::CycleFrameCap => self.frame_cap = self.frame_cap.next(),
        }
    }

    fn poll_pointer(&mut self) -> bool {
        self.pointer.begin_frame();
        let Some(event) = self.tablet.as_ref().and_then(UsbTablet::poll) else {
            return false;
        };
        let screen = self.display.size();
        self.pointer.apply(event, screen);

        let mut queued = None;
        pointer_dispatch::dispatch_pointer(
            &self.pointer,
            screen,
            &self.viewport,
            self.show_hud,
            self.invert_scroll,
            self.tool,
            self.step_count,
            &mut self.water,
            |act| queued = Some(act),
        );
        if let Some(act) = queued {
            self.apply(act);
        }
        true
    }

    fn render(&mut self) {
        let metrics = self.clock.metrics(self.frame_cap);
        let (vpos, _) = self.pointer.project(&self.viewport);
        let wave_height = if self.tool == PointerTool::Boat {
            self.water.wave_height_at(vpos)
        } else {
            32
        };

        let mut banner = StackBuf::<112>::new();
        uefi::format_platform_banner(&mut banner, self.display.size());

        let hud_state = HudState {
            fps: metrics.fps,
            target_fps: metrics.target_fps,
            work_tenths_ms: metrics.work_tenths_ms,
            paused: self.water.is_paused(),
            speed: self.water.speed(),
            seeds: self.water.seed_count(),
            palette: self.water.palette(),
            lights_on: self.water.lights_on(),
            rave: self.lights.is_rave(),
            tool: self.tool,
            platform_banner: banner.as_str(),
        };

        let mut canvas = self.display.canvas();
        self.water.render(&mut canvas);
        if self.show_hud {
            hud::render(&mut canvas, &hud_state);
        }
        if self.show_help {
            hud::draw_help_overlay(&mut canvas);
        }
        if self.pointer.is_visible() {
            hud::draw_cursor(
                &mut canvas,
                CursorRenderState {
                    pos: self.pointer.pos(),
                    tool: self.tool,
                    wave_height,
                    left_down: self.pointer.left_down(),
                    right_down: self.pointer.right_down(),
                },
            );
        }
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
