// src/geom.rs

use core::num::NonZeroUsize;

/// Resolution-independent horizontal coordinate space shared by the water shader and pointer state.
pub const VIRTUAL_WIDTH: usize = 800;

/// Signed logical shader width (`0..=800`) for integer math in physics and shaders.
#[expect(clippy::cast_possible_truncation, reason = "VIRTUAL_WIDTH is 800, well within i32::MAX")]
pub const VIRTUAL_W: i32 = VIRTUAL_WIDTH as i32;

/// Non-empty physical framebuffer dimensions in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenSize {
    pub width: NonZeroUsize,
    pub height: NonZeroUsize,
}

impl ScreenSize {
    /// Construct a non-empty `ScreenSize`, returning `None` if either dimension is zero.
    pub const fn new(width: usize, height: usize) -> Option<Self> {
        match (NonZeroUsize::new(width), NonZeroUsize::new(height)) {
            (Some(width), Some(height)) => Some(Self { width, height }),
            _ => None,
        }
    }

    /// Construct a `ScreenSize` clamping degenerate `0` dimensions to `1`.
    pub const fn new_clamped(width: usize, height: usize) -> Self {
        let w = match NonZeroUsize::new(width) {
            Some(w) => w,
            None => NonZeroUsize::MIN,
        };
        let h = match NonZeroUsize::new(height) {
            Some(h) => h,
            None => NonZeroUsize::MIN,
        };
        Self { width: w, height: h }
    }

    pub const fn width(self) -> usize {
        self.width.get()
    }

    pub const fn height(self) -> usize {
        self.height.get()
    }
}

/// Physical pixel coordinates `(0..width, 0..height)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ScreenPos {
    pub x: usize,
    pub y: usize,
}

impl ScreenPos {
    pub const fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }
}

/// Logical shader coordinates `(0..800, 0..virtual_height)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct VirtualPos {
    pub x: i32,
    pub y: i32,
}

impl VirtualPos {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// Logical shader movement delta between frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct VirtualDelta {
    pub dx: i32,
    pub dy: i32,
}

impl VirtualDelta {
    pub const fn new(dx: i32, dy: i32) -> Self {
        Self { dx, dy }
    }
}

/// Axis-aligned rectangle in physical screen coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

impl Rect {
    pub const fn new(x: usize, y: usize, width: usize, height: usize) -> Self {
        Self { x, y, width, height }
    }

    pub const fn contains(self, pos: ScreenPos) -> bool {
        pos.x >= self.x && pos.x < self.x.saturating_add(self.width) && pos.y >= self.y && pos.y < self.y.saturating_add(self.height)
    }
}

/// Aspect-preserving projection between physical screen pixels and the virtual shader grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Viewport {
    screen: ScreenSize,
    virtual_height: i32,
}

impl Viewport {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::arithmetic_side_effects,
        reason = "screen.width is NonZeroUsize and aspect-scaled height fits in i32"
    )]
    pub const fn new(screen: ScreenSize) -> Self {
        let vh = ((screen.height() as i64 * VIRTUAL_WIDTH as i64) / screen.width() as i64) as i32;
        let virtual_height = if vh < 1 { 1 } else { vh };
        Self { screen, virtual_height }
    }

    pub const fn screen(self) -> ScreenSize {
        self.screen
    }

    pub const fn virtual_width(self) -> i32 {
        VIRTUAL_W
    }

    pub const fn virtual_height(self) -> i32 {
        self.virtual_height
    }

    #[expect(
        clippy::cast_possible_truncation,
        clippy::arithmetic_side_effects,
        reason = "screen dimensions are NonZeroUsize and projected coordinates are bounded by 0..=800 and virtual_height"
    )]
    pub const fn to_virtual(self, pos: ScreenPos) -> VirtualPos {
        let vx = ((pos.x as u64 * VIRTUAL_WIDTH as u64) / self.screen.width() as u64) as i32;
        let vy = ((pos.y as u64 * self.virtual_height.cast_unsigned() as u64) / self.screen.height() as u64) as i32;
        VirtualPos::new(vx, vy)
    }
}
