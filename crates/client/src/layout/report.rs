//! Where the parts of the report sit.

use crate::layout::part::corners;
use bevy::math::{Rect, Vec2};

pub(crate) const ABOUT: Rect = Rect {
    min: Vec2::new(460.0, 190.0),
    max: Vec2::new(1460.0, 380.0),
};
/// Where the player writes (wide only: a phone has no keyboard).
pub(crate) const MESSAGE: Rect = Rect {
    min: Vec2::new(460.0, 396.0),
    max: Vec2::new(1460.0, 700.0),
};
pub(crate) const EXPORTS: Rect = Rect {
    min: Vec2::new(410.0, 720.0),
    max: Vec2::new(1510.0, 810.0),
};
/// A phone's: the title, what it holds, the buttons, the result.
pub(crate) const PHONE: [Rect; 4] = [
    corners(10.0, 4.0, 1160.0, 52.0),
    corners(20.0, 54.0, 1150.0, 322.0),
    corners(200.0, 326.0, 970.0, 392.0),
    corners(60.0, 396.0, 1110.0, 466.0),
];
/// What became of the export: a path may take a few lines.
pub(crate) const RESULT: Rect = Rect {
    min: Vec2::new(360.0, 830.0),
    max: Vec2::new(1560.0, 960.0),
};
