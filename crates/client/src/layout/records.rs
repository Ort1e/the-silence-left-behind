//! Where the list of records sits.

use bevy::math::{Rect, Vec2};

pub(crate) const LIST: Rect = Rect {
    min: Vec2::new(40.0, 150.0),
    max: Vec2::new(1880.0, 890.0),
};
pub(crate) const PHONE_LIST: Rect = Rect {
    min: Vec2::new(10.0, 78.0),
    max: Vec2::new(1160.0, 478.0),
};
