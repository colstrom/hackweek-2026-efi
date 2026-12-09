// src/input/pointer.rs

use bitflags::bitflags;
use bounded_integer::BoundedU16;

use crate::geom::ScreenPos;
use crate::geom::ScreenSize;
use crate::geom::Viewport;
use crate::geom::VirtualDelta;
use crate::geom::VirtualPos;

/// Clamped USB HID absolute tablet coordinate (`0..=32767`).
pub type TabletAxis = BoundedU16<0, 32767>;

/// Clamp a raw 16-bit HID axis report into the valid `0..=32767` tablet range.
pub const fn clamp_tablet_axis(raw: u16) -> TabletAxis {
    TabletAxis::new_saturating(raw)
}

bitflags! {
    /// Mouse/tablet button bitmask.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
    pub struct Buttons: u8 {
        const LEFT = 0x01;
        const RIGHT = 0x02;
        const MIDDLE = 0x04;
    }
}

/// Hardware-agnostic pointer input report emitted by absolute (`usb-tablet`) or relative (`usb-mouse`) devices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerEvent {
    Absolute { x: u16, y: u16, buttons: Buttons, wheel: i8 },
    Relative { dx: i8, dy: i8, buttons: Buttons, wheel: i8 },
}

/// Screen-space pointer state tracking position, button edges, and scroll wheel deltas.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pointer {
    visible: bool,
    last_abs: Option<(TabletAxis, TabletAxis)>,
    pos: ScreenPos,
    prev_pos: ScreenPos,
    buttons: Buttons,
    clicked: Buttons,
    wheel_delta: i32,
}

impl Pointer {
    pub const fn is_visible(&self) -> bool {
        self.visible
    }

    pub const fn pos(&self) -> ScreenPos {
        self.pos
    }

    pub const fn left_down(&self) -> bool {
        self.buttons.contains(Buttons::LEFT)
    }

    pub const fn right_down(&self) -> bool {
        self.buttons.contains(Buttons::RIGHT)
    }

    pub const fn left_clicked(&self) -> bool {
        self.clicked.contains(Buttons::LEFT)
    }

    pub const fn right_clicked(&self) -> bool {
        self.clicked.contains(Buttons::RIGHT)
    }

    pub const fn middle_clicked(&self) -> bool {
        self.clicked.contains(Buttons::MIDDLE)
    }

    pub const fn wheel_delta(&self) -> i32 {
        self.wheel_delta
    }

    /// Clear single-frame edge flags before polling input devices.
    pub const fn begin_frame(&mut self) {
        self.clicked = Buttons::empty();
        self.wheel_delta = 0;
        self.prev_pos = self.pos;
    }

    /// Apply a raw pointer event onto `screen`, updating position, button edges, and wheel delta.
    #[expect(clippy::cast_possible_wrap, reason = "screen dimensions fit in isize")]
    pub fn apply(&mut self, event: PointerEvent, screen: ScreenSize) {
        let first_seen = !self.visible;
        self.visible = true;

        let next_buttons = match event {
            PointerEvent::Absolute { x, y, buttons, wheel } => {
                let ax = clamp_tablet_axis(x);
                let ay = clamp_tablet_axis(y);
                self.last_abs = Some((ax, ay));
                self.pos = scale_absolute(ax, ay, screen);
                self.wheel_delta = self.wheel_delta.saturating_add(i32::from(wheel));
                buttons
            }
            PointerEvent::Relative { dx, dy, buttons, wheel } => {
                self.last_abs = None;
                let max_x = (screen.width() as isize).saturating_sub(1);
                let max_y = (screen.height() as isize).saturating_sub(1);
                let nx = (self.pos.x as isize)
                    .saturating_add(isize::from(dx))
                    .clamp(0, max_x)
                    .cast_unsigned();
                let ny = (self.pos.y as isize)
                    .saturating_add(isize::from(dy))
                    .clamp(0, max_y)
                    .cast_unsigned();
                self.pos = ScreenPos::new(nx, ny);
                self.wheel_delta = self.wheel_delta.saturating_add(i32::from(wheel));
                buttons
            }
        };

        if first_seen {
            self.prev_pos = self.pos;
        }
        self.clicked = self.clicked.union(next_buttons.difference(self.buttons));
        self.buttons = next_buttons;
    }

    /// Re-project screen position when the display resolution changes.
    pub fn resize(&mut self, old_screen: ScreenSize, new_screen: ScreenSize) {
        if !self.visible {
            return;
        }
        if let Some((ax, ay)) = self.last_abs {
            self.pos = scale_absolute(ax, ay, new_screen);
        } else {
            let nx = self.pos.x.saturating_mul(new_screen.width()) / old_screen.width;
            let ny = self.pos.y.saturating_mul(new_screen.height()) / old_screen.height;
            self.pos = ScreenPos::new(
                nx.min(new_screen.width().saturating_sub(1)),
                ny.min(new_screen.height().saturating_sub(1)),
            );
        }
        self.prev_pos = self.pos;
    }

    /// Project current screen position and frame movement delta into virtual shader coordinates.
    pub const fn project(&self, viewport: &Viewport) -> (VirtualPos, VirtualDelta) {
        let curr = viewport.to_virtual(self.pos);
        let prev = viewport.to_virtual(self.prev_pos);
        (
            curr,
            VirtualDelta::new(curr.x.saturating_sub(prev.x), curr.y.saturating_sub(prev.y)),
        )
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::arithmetic_side_effects,
    reason = "axis_max is 32767 and scaled coordinates are bounded by screen dimensions"
)]
const fn scale_absolute(ax: TabletAxis, ay: TabletAxis, screen: ScreenSize) -> ScreenPos {
    let axis_max = TabletAxis::MAX.get() as u64;
    let max_x = (screen.width() as u64).saturating_sub(1);
    let max_y = (screen.height() as u64).saturating_sub(1);
    let px = ((ax.get() as u64).saturating_mul(max_x) / axis_max) as usize;
    let py = ((ay.get() as u64).saturating_mul(max_y) / axis_max) as usize;
    ScreenPos::new(px, py)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absolute_and_relative_events_update_edges_and_bounds() {
        let screen = ScreenSize::new_clamped(800, 600);
        let mut ptr = Pointer::default();

        ptr.begin_frame();
        ptr.apply(
            PointerEvent::Absolute {
                x: 32767,
                y: 0,
                buttons: Buttons::LEFT,
                wheel: 1,
            },
            screen,
        );
        assert!(ptr.is_visible());
        assert_eq!(ptr.pos(), ScreenPos::new(799, 0));
        assert!(ptr.left_clicked());
        assert_eq!(ptr.wheel_delta(), 1);

        ptr.begin_frame();
        ptr.apply(
            PointerEvent::Relative {
                dx: 50,
                dy: -20,
                buttons: Buttons::LEFT,
                wheel: 0,
            },
            screen,
        );
        assert_eq!(ptr.pos(), ScreenPos::new(799, 0));
        assert!(!ptr.left_clicked());
        assert!(ptr.left_down());
    }

    #[test]
    fn out_of_range_tablet_coordinates_clamp_cleanly() {
        let screen = ScreenSize::new_clamped(1920, 1080);
        let mut ptr = Pointer::default();

        ptr.begin_frame();
        ptr.apply(
            PointerEvent::Absolute {
                x: u16::MAX,
                y: 45_000,
                buttons: Buttons::empty(),
                wheel: 0,
            },
            screen,
        );
        assert_eq!(ptr.pos(), ScreenPos::new(1919, 1079));
    }
}
