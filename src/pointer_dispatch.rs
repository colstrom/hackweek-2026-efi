// src/pointer_dispatch.rs

use hackweek_2026_efi::geom::ScreenSize;
use hackweek_2026_efi::geom::Viewport;
use hackweek_2026_efi::hud;
use hackweek_2026_efi::input::Action;
use hackweek_2026_efi::input::Pointer;
use hackweek_2026_efi::input::PointerTool;
use hackweek_2026_efi::water::WaterImpulse;
use hackweek_2026_efi::water::WaterSim;

/// Route a polled `Pointer` frame into HUD `Action`s or direct `WaterSim` interactions.
pub(crate) fn dispatch_pointer(
    pointer: &Pointer,
    screen: ScreenSize,
    viewport: &Viewport,
    show_hud: bool,
    invert_scroll: bool,
    tool: PointerTool,
    step_count: u32,
    water: &mut WaterSim,
    mut on_action: impl FnMut(Action),
) {
    let (vpos, vdelta) = pointer.project(viewport);

    if pointer.wheel_delta() != 0 {
        let sign = if invert_scroll { -2 } else { 2 };
        water.adjust_seed_count(pointer.wheel_delta() as isize * sign);
    }
    if pointer.middle_clicked() {
        on_action(Action::Reset);
    }
    if pointer.left_clicked() {
        let pos = pointer.pos();
        if show_hud && let Some(p) = hud::hit_test_swatch(screen, pos) {
            on_action(Action::SetPalette(p));
        } else if show_hud && let Some(act) = hud::hit_test_top_banner(screen, pos, false) {
            on_action(act);
        } else {
            match tool {
                PointerTool::Grab => water.apply_impulse(WaterImpulse::Grab(vpos)),
                PointerTool::Drop => {
                    water.apply_impulse(WaterImpulse::DropSeed(vpos));
                    water.apply_impulse(WaterImpulse::Splash { pos: vpos, strength: 70 });
                }
                PointerTool::Boat => water.apply_impulse(WaterImpulse::Splash { pos: vpos, strength: 95 }),
            }
        }
    } else if pointer.left_down() && water.is_grabbing() {
        water.apply_impulse(WaterImpulse::Drag(vpos));
    } else if !pointer.left_down() && water.is_grabbing() {
        water.apply_impulse(WaterImpulse::Release(vdelta));
    }

    if pointer.right_clicked() {
        let pos = pointer.pos();
        if show_hud && let Some(act) = hud::hit_test_top_banner(screen, pos, true) {
            on_action(act);
        } else {
            water.apply_impulse(WaterImpulse::Shockwave(vpos));
            water.apply_impulse(WaterImpulse::Splash { pos: vpos, strength: 120 });
        }
    }
    if tool == PointerTool::Boat && (vdelta.dx != 0 || vdelta.dy != 0) && (step_count & 3) == 0 {
        water.apply_impulse(WaterImpulse::Splash { pos: vpos, strength: 36 });
    }
    water.apply_impulse(WaterImpulse::HoverWake(vpos));
}
