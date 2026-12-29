//! What every rect is made with, on the 1920x1080 design screen.
//! The numbers are pure, so tests lay the parts out headless.

use crate::layout;
use bevy::math::{Rect, Vec2};

/// A rect from its top-left corner and size, in design pixels.
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x, y, x + w, y + h)
}

/// The design frame's rect in a window of this size: scaled by `min(W / dw, H / dh)`.
pub fn to_window(r: Rect, window: Vec2) -> Rect {
    let k = layout::scale(window.x, window.y);
    Rect::from_corners(r.min * k, r.max * k)
}

/// Whether two rects share some area (touching edges don't).
pub fn overlap(a: Rect, b: Rect) -> bool {
    let i = a.intersect(b);
    i.width() > 0.0 && i.height() > 0.0
}

/// A rect from its two corners, for the tables of rects.
pub(crate) const fn corners(x: f32, y: f32, to_x: f32, to_y: f32) -> Rect {
    Rect {
        min: Vec2::new(x, y),
        max: Vec2::new(to_x, to_y),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_scales_by_its_smaller_side() {
        let r = rect(10.0, 20.0, 100.0, 50.0);
        let same = to_window(r, Vec2::new(1920.0, 1080.0));
        assert_eq!(same, r);
        let half = to_window(r, Vec2::new(960.0, 700.0));
        assert_eq!(half, rect(5.0, 10.0, 50.0, 25.0));
    }
}
