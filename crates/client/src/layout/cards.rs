//! Where the run's cards sit: the deck.

use bevy::math::{Rect, Vec2};

pub(crate) const DECK: Rect = Rect {
    min: Vec2::new(60.0, 200.0),
    max: Vec2::new(1268.0, 920.0),
};
