//! The message line's rect, just above the ActionBar.

use crate::layout::part::rect;
use crate::layout::{Layout, action_bar, sizes};
use bevy::math::Rect;

/// One line of body text, a step above the ActionBar.
pub fn line(l: Layout) -> Rect {
    let bar = action_bar::bar(l);
    let (m, gap, h) = l.pick(
        (sizes::SPACE_L, sizes::SPACE_M, 40.0),
        (10.0, sizes::SPACE_S, 36.0),
    );
    rect(m, bar.min.y - gap - h, bar.width() - 2.0 * m, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::panel;
    use crate::layout::part::overlap;

    #[test]
    fn rects_in_both_frames() {
        assert_eq!(line(Layout::Wide), rect(24.0, 910.0, 1872.0, 40.0));
        assert_eq!(line(Layout::Compact), rect(10.0, 442.0, 1150.0, 36.0));
        for l in [Layout::Wide, Layout::Compact] {
            let p = panel::area(l);
            assert!(p.contains(line(l).min) && p.contains(line(l).max), "{l:?}");
            assert!(!overlap(line(l), action_bar::bar(l)));
        }
    }
}
