//! The ConfirmDialog's rects: the box in the middle of the screen, Cancel on the left of the action.

use crate::layout;
use crate::layout::part::rect;
use crate::layout::{button, sizes};
use bevy::math::Rect;

/// One of its two buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Answer {
    #[default]
    Cancel,
    Action,
}

/// The box: 653x300 in the middle.
pub fn area() -> Rect {
    let s = layout::TABLE.screen;
    let w = 653.0;
    let h = 300.0;
    rect((s.x - w) / 2.0, (s.y - h) / 2.0, w, h)
}

/// A button, along the bottom of the box.
pub fn button(a: Answer) -> Rect {
    let r = area();
    let gap = sizes::SPACE_L;
    let w = (r.width() - 3.0 * gap) / 2.0;
    let h = button::height(true);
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
    fn the_rects_are_those_of_the_spec() {
        assert_eq!(area(), rect(633.5, 390.0, 653.0, 300.0));
        let (c, a) = (button(Answer::Cancel), button(Answer::Action));
        assert!(c.max.x < a.min.x && !overlap(c, a),);
        for b in [c, a] {
            assert!(area().contains(b.min) && area().contains(b.max),);
        }
    }
}
