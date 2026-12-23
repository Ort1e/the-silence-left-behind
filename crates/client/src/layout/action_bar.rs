//! The ActionBar: the only place for Back (left) and the main action (right); a Pager sits in its
//! middle when the screen has pages.

use crate::layout::part::rect;
use crate::layout::{Layout, button, sizes};
use bevy::math::Rect;

/// The whole bar: `0,966 1920x114` wide, `0,486 1170x54` on the phone.
pub fn bar(l: Layout) -> Rect {
    match l {
        Layout::Wide => rect(0.0, 966.0, 1920.0, sizes::BOTTOM_BAR),
        Layout::Compact => rect(0.0, 486.0, 1170.0, 54.0),
    }
}

fn button_size(l: Layout) -> (f32, f32) {
    (l.pick(360.0, 280.0), button::height(l, true))
}

/// The edge between the buttons and the screen's sides, and their top.
fn margin_top(l: Layout) -> (f32, f32) {
    l.pick((sizes::SPACE_L, 985.0), (10.0, 486.0))
}

/// Back: `24,985 360x76` wide, `10,486 280x44` on the phone. Always there, always with one label.
pub fn back(l: Layout) -> Rect {
    let (w, h) = button_size(l);
    let (m, top) = margin_top(l);
    rect(m, top, w, h)
}

/// The main action, the mirror of Back.
pub fn main(l: Layout) -> Rect {
    let (w, h) = button_size(l);
    let (m, top) = margin_top(l);
    rect(l.screen().x - m - w, top, w, h)
}

/// The room between them, for a Pager.
pub fn middle(l: Layout) -> Rect {
    let (b, m) = (back(l), main(l));
    let gap = l.pick(sizes::SPACE_L, sizes::SPACE_M);
    Rect::new(b.max.x + gap, b.min.y, m.min.x - gap, b.max.y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::part::overlap;

    #[test]
    fn rects_in_both_frames() {
        assert_eq!(back(Layout::Wide), rect(24.0, 985.0, 360.0, 76.0));
        assert_eq!(main(Layout::Wide), rect(1536.0, 985.0, 360.0, 76.0));
        assert_eq!(back(Layout::Compact), rect(10.0, 486.0, 280.0, 44.0));
        assert_eq!(main(Layout::Compact), rect(880.0, 486.0, 280.0, 44.0));
        assert_eq!(middle(Layout::Wide).center().x, 960.0);
        assert_eq!(middle(Layout::Compact).center().x, 585.0);
    }

    #[test]
    fn nothing_overlaps_inside() {
        for l in [Layout::Wide, Layout::Compact] {
            let parts = [back(l), middle(l), main(l)];
            for (n, a) in parts.iter().enumerate() {
                let inside = bar(l);
                assert!(
                    inside.contains(a.min) && inside.contains(a.max),
                    "{l:?} {a:?}"
                );
                for b in &parts[n + 1..] {
                    assert!(!overlap(*a, *b), "{l:?}: {a:?} {b:?}");
                }
            }
        }
    }
}
