//! Where the parts of the route screen sit, and its map.

use crate::layout::Layout;
use bevy::math::{Rect, Vec2};

pub(crate) const TITLE: Rect = Rect {
    min: Vec2::new(40.0, 84.0),
    max: Vec2::new(1880.0, 142.0),
};
pub(crate) const PHONE_TITLE: Rect = Rect {
    min: Vec2::new(10.0, 8.0),
    max: Vec2::new(360.0, 70.0),
};
/// Whose route, then the biome: a column on the left, a row at the top of a phone.
pub(crate) const TABS: Rect = Rect {
    min: Vec2::new(40.0, 150.0),
    max: Vec2::new(460.0, 700.0),
};
pub(crate) const PHONE_TABS: Rect = Rect {
    min: Vec2::new(370.0, 8.0),
    max: Vec2::new(1162.0, 70.0),
};
/// The stop picked.
pub(crate) const STOP: Rect = Rect {
    min: Vec2::new(1460.0, 150.0),
    max: Vec2::new(1880.0, 700.0),
};
pub(crate) const PHONE_STOP: Rect = Rect {
    min: Vec2::new(10.0, 404.0),
    max: Vec2::new(1160.0, 478.0),
};

/// Where the route screen draws its map (its own frame).
pub(crate) fn route_area(layout: Layout) -> Rect {
    layout.pick(
        Rect::new(480.0, 150.0, 1440.0, 890.0),
        Rect::new(16.0, 100.0, 1154.0, 344.0),
    )
}
