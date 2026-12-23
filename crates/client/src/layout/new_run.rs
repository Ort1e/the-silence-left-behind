//! Where the choices of a new run sit.

use bevy::math::{Rect, Vec2};

pub(crate) const CHOICES: Rect = Rect {
    min: Vec2::new(360.0, 160.0),
    max: Vec2::new(1560.0, 520.0),
};
pub(crate) const PHONE_CHOICES: Rect = Rect {
    min: Vec2::new(10.0, 78.0),
    max: Vec2::new(1160.0, 478.0),
};
