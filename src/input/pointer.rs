// src/input/pointer.rs

use crate::geom::ScreenPos;
use crate::geom::ScreenSize;
use crate::geom::Viewport;
use crate::geom::VirtualDelta;
use crate::geom::VirtualPos;

const TABLET_AXIS_MAX: u64 = 32767;

/// Mouse/tablet button bitmask.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Buttons(pub u8);

impl Buttons {
    pub const LEFT: u8 = 0x01;
    pub const RIGHT: u8 = 0x02;
    pub const MIDDLE: u8 = 0x04;

    pub const fn left(self) -> bool {
        (self.0 & Self::LEFT) != 0
    }

    pub const fn right(self) -> bool {
        (self.0 & Self::RIGHT) != 0
    }

    pub const fn middle(self) -> bool {
        (self.0 & Self::MIDDLE) != 0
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
    last_abs: Option<(u16, u16)>,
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
        self.buttons.left()
    }

    pub const fn right_down(&self) -> bool {
        self.buttons.right()
    }

    pub const fn left_clicked(&self) -> bool {
        self.clicked.left()
    }

    pub const fn right_clicked(&self) -> bool {
        self.clicked.right()
    }

    pub const fn middle_clicked(&self) -> bool {
        self.clicked.middle()
    }

    pub const fn wheel_delta(&self) -> i32 {
        self.wheel_delta
    }

    /// Clear single-frame edge flags before polling input devices.
    pub const fn begin_frame(&mut self) {
        self.clicked = Buttons(0);
        self.wheel_delta = 0;
        self.prev_pos = self.pos;
    }

    /// Apply a raw pointer event onto `screen`, updating position, button edges, and wheel delta.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "screen dimensions fit in isize"
    )]
    pub fn apply(&mut self, event: PointerEvent, screen: ScreenSize) {
        let first_seen = !self.visible;
        self.visible = true;

        let next_buttons = match event {
            PointerEvent::Absolute { x, y, buttons, wheel } => {
                self.last_abs = Some((x, y));
                self.pos = scale_absolute(x, y, screen);
                self.wheel_delta += i32::from(wheel);
                buttons
            }
            PointerEvent::Relative { dx, dy, buttons, wheel } => {
                self.last_abs = None;
                let nx = (self.pos.x as isize + isize::from(dx))
                    .clamp(0, screen.width() as isize - 1)
                    .cast_unsigned();
                let ny = (self.pos.y as isize + isize::from(dy))
                    .clamp(0, screen.height() as isize - 1)
                    .cast_unsigned();
                self.pos = ScreenPos::new(nx, ny);
                self.wheel_delta += i32::from(wheel);
                buttons
            }
        };

        if first_seen {
            self.prev_pos = self.pos;
        }
        self.clicked.0 |= next_buttons.0 & !self.buttons.0;
        self.buttons = next_buttons;
    }

    /// Re-project screen position when the display resolution changes.
    pub fn resize(&mut self, old_screen: ScreenSize, new_screen: ScreenSize) {
        if !self.visible {
            return;
        }
        if let Some((rx, ry)) = self.last_abs {
            self.pos = scale_absolute(rx, ry, new_screen);
        } else {
            let nx = (self.pos.x * new_screen.width()) / old_screen.width();
            let ny = (self.pos.y * new_screen.height()) / old_screen.height();
            self.pos = ScreenPos::new(nx.min(new_screen.width() - 1), ny.min(new_screen.height() - 1));
        }
        self.prev_pos = self.pos;
    }

    /// Project current screen position and frame movement delta into virtual shader coordinates.
    pub const fn project(&self, viewport: &Viewport) -> (VirtualPos, VirtualDelta) {
        let curr = viewport.to_virtual(self.pos);
        let prev = viewport.to_virtual(self.prev_pos);
        (curr, VirtualDelta::new(curr.x - prev.x, curr.y - prev.y))
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "scaled pixel coordinates are bounded by screen dimensions"
)]
const fn scale_absolute(raw_x: u16, raw_y: u16, screen: ScreenSize) -> ScreenPos {
    let rx = if raw_x as u64 > TABLET_AXIS_MAX {
        TABLET_AXIS_MAX
    } else {
        raw_x as u64
    };
    let ry = if raw_y as u64 > TABLET_AXIS_MAX {
        TABLET_AXIS_MAX
    } else {
        raw_y as u64
    };
    let px = ((rx * (screen.width() as u64 - 1)) / TABLET_AXIS_MAX) as usize;
    let py = ((ry * (screen.height() as u64 - 1)) / TABLET_AXIS_MAX) as usize;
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
                buttons: Buttons(Buttons::LEFT),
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
                buttons: Buttons(Buttons::LEFT),
                wheel: 0,
            },
            screen,
        );
        assert_eq!(ptr.pos(), ScreenPos::new(799, 0));
        assert!(!ptr.left_clicked());
        assert!(ptr.left_down());
    }
}
