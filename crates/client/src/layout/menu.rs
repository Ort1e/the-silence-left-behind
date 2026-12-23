//! Where the parts of the start menu sit.

use crate::layout::Layout;
use bevy::math::{Rect, Vec2};

/// A column of buttons as wide as each other, in the middle: 7 fit above the notice.
pub(crate) const BUTTONS: Rect = Rect {
    min: Vec2::new(660.0, 304.0),
    max: Vec2::new(1260.0, 960.0),
};
pub(crate) const PHONE_BUTTONS: Rect = Rect {
    min: Vec2::new(345.0, 128.0),
    max: Vec2::new(825.0, 476.0),
};
/// Where the column of a menu's buttons is.
pub fn area(layout: Layout) -> Rect {
    layout.pick(BUTTONS, PHONE_BUTTONS)
}

pub(crate) const INTRO: Rect = Rect {
    min: Vec2::new(160.0, 256.0),
    max: Vec2::new(1760.0, 296.0),
};
