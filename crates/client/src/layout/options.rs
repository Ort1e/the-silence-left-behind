//! Where the choices of the options sit.

use bevy::math::{Rect, Vec2};

pub(crate) const CHOICES: Rect = Rect {
    min: Vec2::new(510.0, 210.0),
    max: Vec2::new(1410.0, 950.0),
};
/// One box of a volume row.
pub(crate) fn level() -> Vec2 {
    Vec2::new(30.0, 34.0)
}
