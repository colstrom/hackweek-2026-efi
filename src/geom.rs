// src/geom.rs

/// Resolution-independent horizontal coordinate space shared by the water shader and pointer state.
pub const VIRTUAL_WIDTH: usize = 800;

/// Physical framebuffer dimensions in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ScreenSize {
    pub width: usize,
    pub height: usize,
}

impl ScreenSize {
    pub const fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }

    pub const fn is_empty(self) -> bool {
        self.width == 0 || self.height == 0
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
    pub const fn new(screen: ScreenSize) -> Self {
        let virtual_height = if screen.width == 0 {
            1
        } else {
            let vh = ((screen.height as i64 * VIRTUAL_WIDTH as i64) / screen.width as i64) as i32;
            if vh < 1 { 1 } else { vh }
        };
        Self { screen, virtual_height }
    }

    pub const fn screen(self) -> ScreenSize {
        self.screen
    }

    pub const fn virtual_width(self) -> i32 {
        VIRTUAL_WIDTH as i32
    }

    pub const fn virtual_height(self) -> i32 {
        self.virtual_height
    }

    pub const fn to_virtual(self, pos: ScreenPos) -> VirtualPos {
        if self.screen.width == 0 || self.screen.height == 0 {
            return VirtualPos::new(0, 0);
        }
        let vx = ((pos.x as u64 * VIRTUAL_WIDTH as u64) / self.screen.width as u64) as i32;
        let vy = ((pos.y as u64 * self.virtual_height as u64) / self.screen.height as u64) as i32;
        VirtualPos::new(vx, vy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_projects_aspect_ratio() {
        let vp = Viewport::new(ScreenSize::new(1600, 900));
        assert_eq!(vp.virtual_width(), 800);
        assert_eq!(vp.virtual_height(), 450);
        assert_eq!(vp.to_virtual(ScreenPos::new(800, 450)), VirtualPos::new(400, 225));
    }

    #[test]
    fn rect_hit_test_bounds() {
        let r = Rect::new(10, 20, 30, 40);
        assert!(r.contains(ScreenPos::new(10, 20)));
        assert!(r.contains(ScreenPos::new(39, 59)));
        assert!(!r.contains(ScreenPos::new(40, 20)));
        assert!(!r.contains(ScreenPos::new(10, 60)));
    }
}
