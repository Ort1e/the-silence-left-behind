//! Where the single fight's setup sits.

use bevy::math::{Rect, Vec2};

pub(crate) const FIGHT: Rect = Rect {
    min: Vec2::new(40.0, 150.0),
    max: Vec2::new(1268.0, 890.0),
};
