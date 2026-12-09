// src/session.rs

use crate::geom::ScreenSize;
use crate::geom::Viewport;
use crate::geom::VirtualDelta;
use crate::gfx::Canvas;
use crate::hud;
use crate::hud::CursorRenderState;
use crate::hud::HudState;
use crate::input::HostCommand;
use crate::input::InputCommand;
use crate::input::LightSwitch;
use crate::input::Pointer;
use crate::input::PointerEvent;
use crate::input::PointerTool;
use crate::input::SimCommand;
use crate::input::UiCommand;
use crate::water::MID_WAVE_HEIGHT;
use crate::water::WaterImpulse;
use crate::water::WaterSim;

/// Host-supplied frame timing telemetry rendered by the HUD.
#[derive(Clone, Copy, Debug)]
pub struct FrameTelemetry<'a> {
    pub fps: u32,
    pub target_fps: Option<u64>,
    pub work_tenths_ms: u32,
    pub platform_banner: &'a str,
}

/// Platform-agnostic interactive simulation session (shared by UEFI and WASM hosts).
#[derive(Debug)]
pub struct Session {
    viewport: Viewport,
    water: WaterSim,
    pointer: Pointer,
    lights: LightSwitch,
    tool: PointerTool,
    step_count: u32,
    show_hud: bool,
    show_help: bool,
    invert_scroll: bool,
}

impl Session {
    /// Create a new interactive session sized to `screen`.
    pub fn new(screen: ScreenSize, invert_scroll: bool) -> Self {
        let viewport = Viewport::new(screen);
        Self {
            viewport,
            water: WaterSim::new(viewport),
            pointer: Pointer::default(),
            lights: LightSwitch::default(),
            tool: PointerTool::default(),
            step_count: 0,
            show_hud: true,
            show_help: false,
            invert_scroll,
        }
    }

    pub const fn screen_size(&self) -> ScreenSize {
        self.viewport.screen()
    }

    pub const fn is_rave(&self) -> bool {
        self.lights.is_rave()
    }

    /// Execute a semantic `InputCommand`, returning any `HostCommand` that requires platform I/O.
    pub fn handle_command(&mut self, cmd: InputCommand) -> Option<HostCommand> {
        match cmd {
            InputCommand::Sim(sim_cmd) => {
                self.apply_sim(sim_cmd);
                None
            }
            InputCommand::Ui(ui_cmd) => self.apply_ui(ui_cmd),
            InputCommand::Host(host_cmd) => Some(host_cmd),
        }
    }

    fn apply_sim(&mut self, cmd: SimCommand) {
        match cmd {
            SimCommand::Reset => {
                self.water.reset();
                self.lights.reset();
            }
            SimCommand::TogglePause => self.water.toggle_pause(),
            SimCommand::ToggleShaderMode => {
                let _ = self.water.toggle_mode();
            }
            SimCommand::AdjustSpeed(delta) => self.water.adjust_speed(delta),
            SimCommand::SetPalette(palette) => self.water.set_palette(palette),
            SimCommand::CyclePalette => {
                let _ = self.water.cycle_palette();
            }
            SimCommand::AdjustSeeds(delta) => {
                let _ = self.water.adjust_seed_count(delta);
            }
        }
    }

    fn apply_ui(&mut self, cmd: UiCommand) -> Option<HostCommand> {
        match cmd {
            UiCommand::Escape if self.show_help => self.show_help = false,
            UiCommand::Escape => return Some(HostCommand::Quit),
            UiCommand::ToggleHud => self.show_hud = !self.show_hud,
            UiCommand::ToggleHelp => self.show_help = !self.show_help,
            UiCommand::ToggleLights => {
                self.lights.toggle();
                if !self.lights.is_rave() {
                    self.water.set_lights(self.lights.is_on());
                }
            }
            UiCommand::ToggleRave => {
                self.lights.toggle_rave();
                if !self.lights.is_rave() {
                    self.water.set_lights(self.lights.is_on());
                }
            }
            UiCommand::CycleTool => {
                self.tool = self.tool.next();
                if self.tool != PointerTool::Grab && self.water.is_grabbing() {
                    self.water.release_grabbed(VirtualDelta::default());
                }
            }
            UiCommand::ToggleInvertScroll => {
                self.invert_scroll = !self.invert_scroll;
                return Some(HostCommand::PersistInvertScroll(self.invert_scroll));
            }
        }
        None
    }

    /// Process a polled pointer event, routing HUD clicks into commands and water interactions into impulses.
    pub fn handle_pointer(&mut self, event: PointerEvent) -> Option<HostCommand> {
        let screen = self.viewport.screen();
        self.pointer.begin_frame();
        self.pointer.apply(event, screen);

        let (vpos, vdelta) = self.pointer.project(&self.viewport);
        let mut host_cmd = None;

        if self.pointer.wheel_delta() != 0 {
            let sign: isize = if self.invert_scroll { -2 } else { 2 };
            let _ = self
                .water
                .adjust_seed_count((self.pointer.wheel_delta() as isize).saturating_mul(sign));
        }
        if self.pointer.middle_clicked() {
            host_cmd = self.handle_command(SimCommand::Reset.into());
        }
        if self.pointer.left_clicked() {
            let pos = self.pointer.pos();
            if self.show_hud
                && let Some(p) = hud::hit_test_swatch(screen, pos)
            {
                host_cmd = self.handle_command(SimCommand::SetPalette(p).into());
            } else if self.show_hud
                && let Some(cmd) = hud::hit_test_top_banner(screen, pos, false)
            {
                host_cmd = self.handle_command(cmd);
            } else {
                match self.tool {
                    PointerTool::Grab => self.water.apply_impulse(WaterImpulse::Grab(vpos)),
                    PointerTool::Drop => {
                        self.water.apply_impulse(WaterImpulse::DropSeed(vpos));
                        self.water.apply_impulse(WaterImpulse::Splash { pos: vpos, strength: 70 });
                    }
                    PointerTool::Boat => self.water.apply_impulse(WaterImpulse::Splash { pos: vpos, strength: 95 }),
                }
            }
        } else if self.pointer.left_down() && self.water.is_grabbing() {
            self.water.apply_impulse(WaterImpulse::Drag(vpos));
        } else if !self.pointer.left_down() && self.water.is_grabbing() {
            self.water.apply_impulse(WaterImpulse::Release(vdelta));
        }

        if self.pointer.right_clicked() {
            let pos = self.pointer.pos();
            if self.show_hud
                && let Some(cmd) = hud::hit_test_top_banner(screen, pos, true)
            {
                host_cmd = self.handle_command(cmd);
            } else {
                self.water.apply_impulse(WaterImpulse::Shockwave(vpos));
                self.water.apply_impulse(WaterImpulse::Splash { pos: vpos, strength: 120 });
            }
        }
        if self.tool == PointerTool::Boat && (vdelta.dx != 0 || vdelta.dy != 0) && self.step_count.is_multiple_of(4) {
            self.water.apply_impulse(WaterImpulse::Splash { pos: vpos, strength: 36 });
        }
        self.water.apply_impulse(WaterImpulse::HoverWake(vpos));
        host_cmd
    }

    /// Advance simulation timers and physics by one frame, returning `true` if redraw is needed.
    pub fn tick(&mut self) -> bool {
        self.lights.tick();
        let dirty = self.water.advance(self.lights.is_rave());
        self.step_count = self.step_count.wrapping_add(1);
        dirty
    }

    /// Resize the session viewport and re-project active water seeds and pointer coordinates.
    pub fn resize(&mut self, new_screen: ScreenSize) {
        let old_screen = self.viewport.screen();
        self.viewport = Viewport::new(new_screen);
        self.water.resize(self.viewport);
        self.pointer.resize(old_screen, new_screen);
    }

    /// Render the water simulation, HUD overlays, and cursor sprite into `canvas`.
    pub fn render(&self, canvas: &mut Canvas<'_>, telemetry: &FrameTelemetry<'_>) {
        let (vpos, _) = self.pointer.project(&self.viewport);
        let wave_height = if self.tool == PointerTool::Boat {
            self.water.wave_height_at(vpos)
        } else {
            MID_WAVE_HEIGHT
        };

        let hud_state = HudState {
            fps: telemetry.fps,
            target_fps: telemetry.target_fps,
            work_tenths_ms: telemetry.work_tenths_ms,
            paused: self.water.is_paused(),
            speed: self.water.speed(),
            seeds: self.water.seed_count(),
            palette: self.water.palette(),
            lights_on: self.water.lights_on(),
            rave: self.lights.is_rave(),
            tool: self.tool,
            platform_banner: telemetry.platform_banner,
        };

        self.water.render(canvas);
        if self.show_hud {
            hud::render(canvas, &hud_state);
        }
        if self.show_help {
            hud::draw_help_overlay(canvas);
        }
        if self.pointer.is_visible() {
            hud::draw_cursor(
                canvas,
                CursorRenderState {
                    pos: self.pointer.pos(),
                    tool: self.tool,
                    wave_height,
                    left_down: self.pointer.left_down(),
                    right_down: self.pointer.right_down(),
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::ScreenPos;
    use crate::input::Buttons;

    #[test]
    fn hud_clicks_and_host_commands_route_cleanly() {
        let screen = ScreenSize::new_clamped(1920, 1080);
        let mut session = Session::new(screen, false);

        assert_eq!(
            session.handle_command(UiCommand::ToggleInvertScroll.into()),
            Some(HostCommand::PersistInvertScroll(true))
        );
        assert_eq!(
            session.handle_command(HostCommand::StepResolution(1).into()),
            Some(HostCommand::StepResolution(1))
        );

        let help_click = PointerEvent::Absolute {
            x: 32760,
            y: 100,
            buttons: Buttons::LEFT,
            wheel: 0,
        };
        assert_eq!(session.handle_pointer(help_click), None);
        assert_eq!(session.handle_command(UiCommand::Escape.into()), None);
        assert_eq!(session.handle_command(UiCommand::Escape.into()), Some(HostCommand::Quit));
        assert_eq!(session.pointer.pos().y, ScreenPos::new(0, (100 * 1079) / 32767).y);
    }
}
