//! What every rect is made with, in each design frame (A wide 1920x1080, C phone 1170x540, as `Layout`).
//! The numbers are pure, so tests lay the parts out headless.

use crate::layout::Layout;
use bevy::math::{Rect, Vec2};

/// A rect from its top-left corner and size, in design pixels.
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x, y, x + w, y + h)
}

/// The design frame's rect in a window of this size: scaled by `min(W / dw, H / dh)`.
pub fn to_window(r: Rect, layout: Layout, window: Vec2) -> Rect {
    let k = layout.scale(window.x, window.y);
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
    fn the_frames_scale_by_their_smaller_side() {
        let r = rect(10.0, 20.0, 100.0, 50.0);
        let same = to_window(r, Layout::Wide, Vec2::new(1920.0, 1080.0));
        assert_eq!(same, r);
        let phone = to_window(r, Layout::Compact, Vec2::new(2340.0, 1400.0));
        assert_eq!(phone, rect(20.0, 40.0, 200.0, 100.0));
    }
}
