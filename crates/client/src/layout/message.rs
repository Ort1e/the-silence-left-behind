//! The message line's rect, just above the ActionBar.

use crate::layout::part::rect;
use crate::layout::{action_bar, sizes};
use bevy::math::Rect;

/// One line of body text, a step above the ActionBar.
pub fn line() -> Rect {
    let bar = action_bar::bar();
    let (m, gap, h) = (sizes::SPACE_L, sizes::SPACE_M, 40.0);
    rect(m, bar.min.y - gap - h, bar.width() - 2.0 * m, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::panel;
    use crate::layout::part::overlap;

    #[test]
    fn the_rects_are_those_of_the_spec() {
        assert_eq!(line(), rect(24.0, 910.0, 1872.0, 40.0));
        let p = panel::area();
        assert!(p.contains(line().min) && p.contains(line().max),);
        assert!(!overlap(line(), action_bar::bar()));
    }
}
