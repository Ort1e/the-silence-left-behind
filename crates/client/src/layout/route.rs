//! Where the parts of the route screen sit, and its map.

use bevy::math::{Rect, Vec2};

pub(crate) const TITLE: Rect = Rect {
    min: Vec2::new(40.0, 84.0),
    max: Vec2::new(1880.0, 142.0),
};
/// Whose route, then the biome: a column on the left.
pub(crate) const TABS: Rect = Rect {
    min: Vec2::new(40.0, 150.0),
    max: Vec2::new(460.0, 700.0),
};
/// The stop picked.
pub(crate) const STOP: Rect = Rect {
    min: Vec2::new(1460.0, 150.0),
    max: Vec2::new(1880.0, 700.0),
};

/// Where the route screen draws its map (its own frame).
pub(crate) fn route_area() -> Rect {
    Rect::new(480.0, 150.0, 1440.0, 890.0)
}
