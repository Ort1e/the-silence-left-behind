//! The Panel's rect: the area that holds one screen's content, between the bars.

use crate::layout::part::rect;
use crate::layout::sizes;
use bevy::math::Rect;

/// The content area: `y 64..966`.
pub fn area() -> Rect {
    rect(0.0, sizes::TOP_BAR, 1920.0, 966.0 - sizes::TOP_BAR)
}

/// The room for the content inside the edge: a step of the spacing scale in.
pub fn inner() -> Rect {
    area().inflate(-sizes::SPACE_L)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::Vec2;

    #[test]
    fn the_rects_are_those_of_the_spec() {
        assert_eq!(area(), Rect::new(0.0, 64.0, 1920.0, 966.0));
        let screen = Rect::from_corners(Vec2::ZERO, crate::layout::TABLE.screen);
        assert!(screen.contains(area().min) && screen.contains(area().max));
        assert!(area().contains(inner().min) && area().contains(inner().max));
    }
}
