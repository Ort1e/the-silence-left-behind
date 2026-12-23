//! Where the words of the run frame's screens sit.

use crate::layout::Layout;
use bevy::math::Rect;

/// Where a screen's one-line title sits (the Guide, the Help, the records), top left of the Panel.
pub fn title_at(l: Layout) -> Rect {
    l.pick(
        Rect::new(40.0, 84.0, 1880.0, 142.0),
        Rect::new(10.0, 8.0, 1160.0, 70.0),
    )
}

/// Where the words of a confirmation (reset progress, reset records) sit, under its banner.
pub fn confirm_words(l: Layout) -> Rect {
    l.pick(
        Rect::new(260.0, 340.0, 1660.0, 480.0),
        Rect::new(20.0, 130.0, 1150.0, 250.0),
    )
}
