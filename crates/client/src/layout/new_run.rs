//! Where the places of a new run's travelers and its seed sit.

use bevy::math::{Rect, Vec2};

pub(crate) const CARDS: Rect = Rect {
    min: Vec2::new(210.0, 160.0),
    max: Vec2::new(1710.0, 690.0),
};
pub(crate) const SEED: Rect = Rect {
    min: Vec2::new(360.0, 710.0),
    max: Vec2::new(1560.0, 920.0),
};
