//! Where the open book sits: the spread in the Panel, the spine in its middle, and the two numbered pages.

use crate::layout::part::corners;
use bevy::math::{Rect, Vec2};

/// The whole open book, inside the Panel, under the screen's head.
pub(crate) const SPREAD: Rect = corners(140.0, 184.0, 1780.0, 938.0);
/// The cover's rim around the spread.
pub(crate) const COVER: f32 = 14.0;
/// How far the leaves under a page stick out of it, toward the rim.
pub(crate) const LEAVES: f32 = 6.0;
/// The groove of a closed cover, along its spine.
pub(crate) const GROOVE: f32 = 56.0;
/// The spine's width, in the middle of the spread.
pub(crate) const SPINE_W: f32 = 28.0;
/// The room for a page's content inside its edge.
pub(crate) const PAGE_PAD: f32 = 32.0;

/// The spine, a strip in the middle of the spread.
pub(crate) fn spine() -> Rect {
    let x = SPREAD.center().x;
    Rect::new(
        x - SPINE_W / 2.0,
        SPREAD.min.y,
        x + SPINE_W / 2.0,
        SPREAD.max.y,
    )
}

/// The left page of the spread.
pub(crate) fn left_page() -> Rect {
    Rect::new(SPREAD.min.x, SPREAD.min.y, spine().min.x, SPREAD.max.y)
}

/// The right page of the spread: the leaf a page turn swings.
pub(crate) fn right_page() -> Rect {
    Rect::new(spine().max.x, SPREAD.min.y, SPREAD.max.x, SPREAD.max.y)
}

/// A board of the open cover: from the middle of the spine to past its page, all around.
pub(crate) fn board(left: bool) -> Rect {
    let rim = SPREAD.inflate(COVER);
    let x = rim.center().x;
    if left {
        Rect::new(rim.min.x, rim.min.y, x, rim.max.y)
    } else {
        Rect::new(x, rim.min.y, rim.max.x, rim.max.y)
    }
}

/// The closed cover: one page wide, centered in the open book's area.
pub(crate) fn cover() -> Rect {
    Rect::from_center_size(
        SPREAD.center(),
        Vec2::new(right_page().width(), SPREAD.height()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::panel;
    use crate::layout::part::overlap;

    #[test]
    fn the_spread_tiles_into_spine_and_pages() {
        let (spine, left, right) = (spine(), left_page(), right_page());
        assert!(!overlap(spine, left) && !overlap(spine, right) && !overlap(left, right));
        assert_eq!(spine.min.x, left.max.x);
        assert_eq!(spine.max.x, right.min.x);
        assert_eq!(left.min, SPREAD.min);
        assert_eq!(right.max, SPREAD.max);
        assert_eq!(spine.min.y, SPREAD.min.y);
        assert_eq!(spine.max.y, SPREAD.max.y);
    }

    #[test]
    fn the_book_sits_in_the_panel() {
        let area = panel::area();
        assert!(area.contains(SPREAD.min) && area.contains(SPREAD.max));
        assert!(SPREAD.contains(right_page().min) && SPREAD.contains(right_page().max));
        assert_eq!(cover().width(), right_page().width());
        assert_eq!(cover().center(), SPREAD.center());
        assert!(SPREAD.contains(cover().min) && SPREAD.contains(cover().max));
    }
}
