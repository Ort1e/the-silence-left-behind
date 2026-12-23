//! Where the bar of a watched challenge sits.

use bevy::math::{Rect, Vec2};

/// Between two fights: the bottom left corner.
pub(crate) const BAR: Rect = Rect {
    min: Vec2::new(24.0, 990.0),
    max: Vec2::new(800.0, 1060.0),
};
pub(crate) const PHONE_BAR: Rect = Rect {
    min: Vec2::new(10.0, 478.0),
    max: Vec2::new(800.0, 536.0),
};
