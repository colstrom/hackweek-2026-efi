// src/app.rs

pub(crate) mod action;
mod lights;
pub(crate) mod tool;

use action::Action;
use lights::LightSwitch;
use tool::PointerTool;

use crate::device::clock::FrameCap;
use crate::device::clock::FrameClock;
use crate::device::display::Display;
use crate::device::keyboard;
use crate::device::tablet::PointerState;
use crate::device::tablet::UsbTablet;
use crate::hud;
use crate::hud::HudState;
use crate::nvram;
use crate::voronoi_water::VoronoiWater;

/// Top-level application state coordinating UEFI devices, simulation stepping, and HUD rendering.
pub(crate) struct App {
    display: Display,
    clock: FrameClock,
    frame_cap: FrameCap,
    tablet: Option<UsbTablet>,
    pointer: PointerState,
    water: VoronoiWater,
    lights: LightSwitch,
    tool: PointerTool,
    tick: i32,
    speed: i32,
    paused: bool,
    show_hud: bool,
    show_help: bool,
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
            lights: LightSwitch::default(),
            tool: PointerTool::default(),
            tick: 0,
            speed: 1,
            paused: false,
            show_hud: true,
            show_help: false,
            invert_scroll: nvram::load_invert_scroll(),
            should_quit: false,
        }
    }

    /// Run the main event and render loop until the user requests exit.
    pub(crate) fn run(&mut self) {
        loop {
            let mut dirty = !self.paused || self.lights.is_rave();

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

            if self.paused {
                if self.water.step_impulses() {
                    dirty = true;
                }
            } else {
                self.water.step();
                self.tick = self.tick.wrapping_add(self.speed);
            }

            if self.lights.is_rave() && (self.tick & 7) == 0 {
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
                self.lights.reset();
                self.speed = 1;
                self.paused = false;
                log::info!("Simulation reset");
            }
            Action::TogglePause => self.paused = !self.paused,
            Action::ToggleHud => self.show_hud = !self.show_hud,
            Action::ToggleHelp => self.show_help = !self.show_help,
            Action::ToggleShaderMode => {
                let mode = self.water.toggle_mode();
                log::info!("Shader mode: {mode:?}");
            }
            Action::TogglePointerMode => {
                self.tool = self.tool.next();
                if self.tool != PointerTool::Grab && self.water.is_grabbing() {
                    self.water.release_grabbed(0, 0);
                }
            }
            Action::ToggleLights => {
                self.lights.toggle();
                if !self.lights.is_rave() {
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
                match self.tool {
                    PointerTool::Grab => self.water.grab_nearest_seed(self.pointer.vx, self.pointer.vy),
                    PointerTool::Drop => {
                        self.water.spawn_seed(self.pointer.vx, self.pointer.vy);
                        self.water.spawn_ripple(self.pointer.vx, self.pointer.vy, 70);
                    }
                    PointerTool::Boat => self.water.spawn_ripple(self.pointer.vx, self.pointer.vy, 95),
                }
            }
        } else if self.pointer.left_down && self.water.is_grabbing() {
            self.water.drag_grabbed(self.pointer.vx, self.pointer.vy);
        } else if !self.pointer.left_down && self.water.is_grabbing() {
            self.water.release_grabbed(self.pointer.dvx, self.pointer.dvy);
        }

        if self.pointer.right_clicked {
            if self.show_hud
                && let Some(action) = hud::hit_test_top_banner(width, height, self.pointer.px, self.pointer.py, true)
            {
                self.apply(action);
            } else {
                self.water.shockwave(self.pointer.vx, self.pointer.vy);
                self.water.spawn_ripple(self.pointer.vx, self.pointer.vy, 120);
            }
        }

        if self.tool == PointerTool::Boat && (self.pointer.dvx != 0 || self.pointer.dvy != 0) && (self.tick & 3) == 0 {
            self.water.spawn_ripple(self.pointer.vx, self.pointer.vy, 36);
        }
        self.water.hover_wake(self.pointer.vx, self.pointer.vy);
        true
    }

    fn render(&mut self) {
        let (width, height) = self.display.resolution();
        let wave_height = if self.tool == PointerTool::Boat {
            self.water.wave_height_at(self.pointer.vx, self.pointer.vy, self.tick)
        } else {
            32
        };
        let hud_state = HudState {
            width,
            height,
            fps: self.clock.fps(),
            target_fps: self.frame_cap.target_fps(),
            work_tenths_ms: self.clock.work_tenths_ms(),
            paused: self.paused,
            speed: self.speed,
            seeds: self.water.seed_count(),
            palette: self.water.palette(),
            lights_on: self.water.lights_on(),
            rave: self.lights.is_rave(),
            tool: self.tool,
        };

        let backbuffer = self.display.backbuffer_mut();
        self.water.render(backbuffer, self.tick);

        if self.show_hud {
            hud::render(backbuffer, &hud_state);
        }
        if self.show_help {
            hud::draw_help_overlay(backbuffer, width, height);
        }
        if self.pointer.visible {
            hud::draw_cursor(
                backbuffer,
                width,
                height,
                self.pointer.px,
                self.pointer.py,
                self.tool,
                wave_height,
                self.pointer.left_down,
                self.pointer.right_down,
            );
        }

        self.display.present();
    }
}
