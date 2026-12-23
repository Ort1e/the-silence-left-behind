//! The ConfirmDialog's rects: the box in the middle of the screen, Cancel on the left of the action.

use crate::layout::part::rect;
use crate::layout::{Layout, button, sizes};
use bevy::math::Rect;

/// One of its two buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Answer {
    #[default]
    Cancel,
    Action,
}

/// The box: 653x300 in the middle wide; 80% of the width on the phone.
pub fn area(l: Layout) -> Rect {
    let s = l.screen();
    let w = l.pick(653.0, s.x * 0.8);
    let h = 300.0;
    rect((s.x - w) / 2.0, (s.y - h) / 2.0, w, h)
}

/// A button, along the bottom of the box.
pub fn button(l: Layout, a: Answer) -> Rect {
    let r = area(l);
    let gap = sizes::SPACE_L;
    let w = (r.width() - 3.0 * gap) / 2.0;
    let h = button::height(l, true);
    let x = match a {
        Answer::Cancel => r.min.x + gap,
        Answer::Action => r.max.x - gap - w,
    };
    rect(x, r.max.y - gap - h, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::part::overlap;

    #[test]
    fn rects_in_both_frames() {
        assert_eq!(area(Layout::Wide), rect(633.5, 390.0, 653.0, 300.0));
        assert_eq!(area(Layout::Compact), rect(117.0, 120.0, 936.0, 300.0));
        for l in [Layout::Wide, Layout::Compact] {
            let (c, a) = (button(l, Answer::Cancel), button(l, Answer::Action));
            assert!(c.max.x < a.min.x && !overlap(c, a), "{l:?}");
            for b in [c, a] {
                assert!(area(l).contains(b.min) && area(l).contains(b.max), "{l:?}");
            }
        }
    }
}
