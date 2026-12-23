//! The Panel's rect: the area that holds one screen's content, between the bars.

use crate::layout::part::rect;
use crate::layout::{Layout, sizes};
use bevy::math::Rect;

/// The content area: `y 64..966` wide, `y 0..486` on the phone (its run chip floats over it).
pub fn area(l: Layout) -> Rect {
    match l {
        Layout::Wide => rect(0.0, sizes::TOP_BAR, 1920.0, 966.0 - sizes::TOP_BAR),
        Layout::Compact => rect(0.0, 0.0, 1170.0, 486.0),
    }
}

/// The room for the content inside the edge: a step of the spacing scale in.
pub fn inner(l: Layout) -> Rect {
    area(l).inflate(-l.pick(sizes::SPACE_L, sizes::SPACE_M))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::Vec2;

    #[test]
    fn rects_in_both_frames() {
        assert_eq!(area(Layout::Wide), Rect::new(0.0, 64.0, 1920.0, 966.0));
        assert_eq!(area(Layout::Compact), Rect::new(0.0, 0.0, 1170.0, 486.0));
        for l in [Layout::Wide, Layout::Compact] {
            let screen = Rect::from_corners(Vec2::ZERO, l.screen());
            assert!(screen.contains(area(l).min) && screen.contains(area(l).max));
            assert!(area(l).contains(inner(l).min) && area(l).contains(inner(l).max));
        }
    }
}
