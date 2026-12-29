//! Where the relics' page sits.

use bevy::math::{Rect, Vec2};

pub(crate) const PAGE: Rect = Rect {
    min: Vec2::new(160.0, 200.0),
    max: Vec2::new(1760.0, 880.0),
};
