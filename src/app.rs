// src/app.rs

pub(crate) mod action;

use core::fmt::Write;

use action::Action;
use uefi::system;

use crate::device::clock::FrameCap;
use crate::device::clock::FrameClock;
use crate::device::display::Display;
use crate::device::keyboard;
use crate::device::tablet::PointerState;
use crate::device::tablet::UsbTablet;
use crate::hud;
use crate::nvram;
use crate::stack_buf::StackBuf;
use crate::voronoi_water::VoronoiWater;

#[cfg(target_arch = "aarch64")]
const TARGET_ARCH: &str = "aarch64";
#[cfg(target_arch = "x86_64")]
const TARGET_ARCH: &str = "x86_64";
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
const TARGET_ARCH: &str = "unknown";

/// Top-level application state coordinating UEFI devices, simulation stepping, and HUD rendering.
pub(crate) struct App {
    display: Display,
    clock: FrameClock,
    frame_cap: FrameCap,
    tablet: Option<UsbTablet>,
    pointer: PointerState,
    water: VoronoiWater,
    tick: i32,
    speed: i32,
    paused: bool,
    show_hud: bool,
    show_help: bool,
    rave: bool,
    light_flips: u8,
    frames_since_flip: u8,
    invert_scroll: bool,
    should_quit: bool,
}

impl App {
    /// Initialize display, hardware clock, USB HID tablet, and persisted NVRAM settings.
    pub(crate) fn init() -> Self {
        let display = Display::init();
        let (width, height) = display.resolution();

        Self {
            display,
            clock: FrameClock::init(),
            frame_cap: FrameCap::default(),
            tablet: UsbTablet::claim(),
            pointer: PointerState::default(),
            water: VoronoiWater::new(width, height),
            tick: 0,
            speed: 1,
            paused: false,
            show_hud: true,
            show_help: false,
            rave: false,
            light_flips: 0,
            frames_since_flip: 0,
            invert_scroll: nvram::load_invert_scroll(),
            should_quit: false,
        }
    }

    /// Run the main event and render loop until the user requests exit.
    pub(crate) fn run(&mut self) {
        loop {
            let mut dirty = !self.paused || self.rave;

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

            self.frames_since_flip = self.frames_since_flip.saturating_add(1);
            if self.frames_since_flip > 45 {
                self.light_flips = 0;
            }

            if self.paused {
                if self.water.step_impulses() {
                    dirty = true;
                }
            } else {
                self.water.step();
                self.tick = self.tick.wrapping_add(self.speed);
            }

            if self.rave && (self.tick & 7) == 0 {
                self.water.rave_pulse();
                dirty = true;
            }

            if dirty {
                self.render();
            }

            self.clock.pace(self.frame_cap);
        }
    }

    fn apply(&mut self, action: Action) {
        match action {
            Action::Quit => self.should_quit = true,
            Action::Escape => {
                if self.show_help {
                    self.show_help = false;
                } else {
                    self.should_quit = true;
                }
            }
            Action::Reset => {
                self.water.reset();
                self.speed = 1;
                self.paused = false;
                self.rave = false;
                self.light_flips = 0;
                log::info!("Simulation reset");
            }
            Action::TogglePause => self.paused = !self.paused,
            Action::ToggleHud => self.show_hud = !self.show_hud,
            Action::ToggleHelp => self.show_help = !self.show_help,
            Action::ToggleLights => {
                if self.rave {
                    self.rave = false;
                    self.light_flips = 0;
                    self.water.set_lights(true);
                } else {
                    self.light_flips = self.light_flips.saturating_add(1);
                    self.frames_since_flip = 0;
                    if self.light_flips >= 6 {
                        self.rave = true;
                        log::info!("THE SYSTEM IS DOWN!");
                    } else {
                        self.water.toggle_lights();
                    }
                }
            }
            Action::ToggleRave => {
                self.rave = !self.rave;
                self.light_flips = 0;
                if !self.rave {
                    self.water.set_lights(true);
                }
            }
            Action::ToggleInvertScroll => {
                self.invert_scroll = !self.invert_scroll;
                nvram::save_invert_scroll(self.invert_scroll);
                log::info!("Invert scroll: {}", self.invert_scroll);
            }
            Action::AdjustSpeed(delta) => self.speed = (self.speed + delta).clamp(0, 8),
            Action::StepMode(delta) => {
                if self.display.step_mode(delta) {
                    let (width, height) = self.display.resolution();
                    self.water.resize(width, height);
                    self.pointer.rescale(width, height);
                }
            }
            Action::SetPalette(palette) => self.water.set_palette(palette),
            Action::CyclePalette => {
                let next = self.water.cycle_palette();
                log::info!("Palette: {next:?}");
            }
            Action::AdjustSeeds(delta) => {
                let count = self.water.adjust_seed_count(delta);
                log::info!("Seeds: {count}");
            }
            Action::CycleFrameCap => {
                self.frame_cap = self.frame_cap.next();
                log::info!("Frame cap: {:?}", self.frame_cap);
            }
        }
    }

    fn poll_pointer(&mut self) -> bool {
        let (width, height) = self.display.resolution();
        let Some(tab) = self.tablet.as_ref() else {
            return false;
        };
        if !tab.update(&mut self.pointer, width, height) {
            return false;
        }

        if self.pointer.wheel_delta != 0 {
            let sign = if self.invert_scroll { -2 } else { 2 };
            self.water.adjust_seed_count(self.pointer.wheel_delta as isize * sign);
        }
        if self.pointer.middle_clicked {
            self.apply(Action::Reset);
        }
        if self.pointer.left_clicked {
            if self.show_hud
                && let Some(palette) = hud::hit_test_swatch(width, height, self.pointer.px, self.pointer.py)
            {
                self.apply(Action::SetPalette(palette));
            } else if self.show_hud
                && let Some(action) = hud::hit_test_top_banner(width, height, self.pointer.px, self.pointer.py, false)
            {
                self.apply(action);
            } else {
                self.water.spawn_seed(self.pointer.vx, self.pointer.vy);
            }
        }
        if self.pointer.right_clicked {
            if self.show_hud
                && let Some(action) = hud::hit_test_top_banner(width, height, self.pointer.px, self.pointer.py, true)
            {
                self.apply(action);
            } else {
                self.water.shockwave(self.pointer.vx, self.pointer.vy);
            }
        }
        self.water.hover_wake(self.pointer.vx, self.pointer.vy);
        true
    }

    fn render(&mut self) {
        let (width, height) = self.display.resolution();
        let backbuffer = self.display.backbuffer_mut();
        self.water.render(backbuffer, self.tick);

        if self.show_hud {
            self.render_hud();
        }
        if self.show_help {
            let backbuffer = self.display.backbuffer_mut();
            hud::draw_help_overlay(backbuffer, width, height);
        }

        if self.pointer.visible {
            let backbuffer = self.display.backbuffer_mut();
            hud::draw_cursor(
                backbuffer,
                width,
                height,
                self.pointer.px,
                self.pointer.py,
                self.pointer.left_down,
                self.pointer.right_down,
            );
        }

        self.display.present();
    }

    fn render_hud(&mut self) {
        let (width, height) = self.display.resolution();
        let uefi_revision = system::uefi_revision();
        let firmware_vendor = system::firmware_vendor();
        let palette = self.water.palette();
        let seeds = self.water.seed_count();
        let state = if self.paused { "PAUSED" } else { "ACTIVE" };
        let lights = if self.rave {
            "LIGHT:RAVE"
        } else if self.water.lights_on() {
            "LIGHTS:ON "
        } else {
            "LIGHTS:OFF"
        };
        let fps = self.clock.fps();
        let work = self.clock.work_tenths_ms();
        let cap = self.frame_cap.target_fps();
        let backbuffer = self.display.backbuffer_mut();

        let mut top = StackBuf::<96>::new();
        match cap {
            Some(target) => {
                let _ = write!(top, "{:>3}/{:<3}FPS", fps, target);
            }
            None => {
                let _ = write!(top, "{:>3}/MAXFPS", fps);
            }
        }
        let _ = write!(
            top,
            " ({:>2}.{}MS) | {} | SPD:{} | SEEDS:{:>2} | {}",
            work / 10,
            work % 10,
            state,
            self.speed,
            seeds,
            lights,
        );
        hud::draw_top_banner(backbuffer, width, height, top.as_str());
        hud::draw_palette_swatches(backbuffer, width, height, palette, self.rave);

        let mut bottom = StackBuf::<112>::new();
        let _ = write!(
            bottom,
            "{} | UEFI {}.{} ({}) | {}x{}",
            TARGET_ARCH,
            uefi_revision.major(),
            uefi_revision.minor(),
            firmware_vendor,
            width,
            height,
        );
        hud::draw_bottom_banner(backbuffer, width, height, bottom.as_str());
    }
}
