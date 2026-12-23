//! Where the journal sits.

use bevy::math::{Rect, Vec2};

pub(crate) const PAGE: Rect = Rect {
    min: Vec2::new(160.0, 200.0),
    max: Vec2::new(1760.0, 700.0),
};
/// Under the page, wide window only: the answers and the line being typed (`presenter::session::console`).
pub(crate) const CONSOLE: Rect = Rect {
    min: Vec2::new(160.0, 712.0),
    max: Vec2::new(1760.0, 930.0),
};
pub(crate) const PHONE_PAGE: Rect = Rect {
    min: Vec2::new(10.0, 78.0),
    max: Vec2::new(1160.0, 470.0),
};
