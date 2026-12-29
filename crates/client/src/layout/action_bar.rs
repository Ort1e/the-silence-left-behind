//! The ActionBar: the only place for Back (left) and the main action (right); a Pager sits in its
//! middle when the screen has pages.

use crate::layout;
use crate::layout::part::rect;
use crate::layout::{button, sizes};
use bevy::math::Rect;

/// The whole bar: `0,966 1920x114`.
pub fn bar() -> Rect {
    rect(0.0, 966.0, 1920.0, sizes::BOTTOM_BAR)
}

fn button_size() -> (f32, f32) {
    (360.0, button::height(true))
}

/// The edge between the buttons and the screen's sides, and their top.
fn margin_top() -> (f32, f32) {
    (sizes::SPACE_L, 985.0)
}

/// Back: `24,985 360x76`. Always there, always with one label.
pub fn back() -> Rect {
    let (w, h) = button_size();
    let (m, top) = margin_top();
    rect(m, top, w, h)
}

/// The main action, the mirror of Back.
pub fn main() -> Rect {
    let (w, h) = button_size();
    let (m, top) = margin_top();
    rect(layout::TABLE.screen.x - m - w, top, w, h)
}

/// The room between them, for a Pager.
pub fn middle() -> Rect {
    let (b, m) = (back(), main());
    let gap = sizes::SPACE_L;
    Rect::new(b.max.x + gap, b.min.y, m.min.x - gap, b.max.y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::part::overlap;

    #[test]
    fn the_rects_are_those_of_the_spec() {
        assert_eq!(back(), rect(24.0, 985.0, 360.0, 76.0));
        assert_eq!(main(), rect(1536.0, 985.0, 360.0, 76.0));
        assert_eq!(middle().center().x, 960.0);
    }

    #[test]
    fn nothing_overlaps_inside() {
        let parts = [back(), middle(), main()];
        for (n, a) in parts.iter().enumerate() {
            let inside = bar();
            assert!(inside.contains(a.min) && inside.contains(a.max), "{a:?}");
            for b in &parts[n + 1..] {
                assert!(!overlap(*a, *b), "{a:?} {b:?}");
            }
        }
    }
}
