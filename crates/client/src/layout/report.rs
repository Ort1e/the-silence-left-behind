//! Where the parts of the report sit.

use bevy::math::{Rect, Vec2};

pub(crate) const ABOUT: Rect = Rect {
    min: Vec2::new(460.0, 190.0),
    max: Vec2::new(1460.0, 380.0),
};
/// Where the player writes.
pub(crate) const MESSAGE: Rect = Rect {
    min: Vec2::new(460.0, 396.0),
    max: Vec2::new(1460.0, 700.0),
};
pub(crate) const EXPORTS: Rect = Rect {
    min: Vec2::new(410.0, 720.0),
    max: Vec2::new(1510.0, 810.0),
};
/// What became of the export: a path may take a few lines.
pub(crate) const RESULT: Rect = Rect {
    min: Vec2::new(360.0, 830.0),
    max: Vec2::new(1560.0, 960.0),
};
