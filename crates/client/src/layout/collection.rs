//! Where the parts of the collection sit.

use crate::layout::part::corners;
use bevy::math::{Rect, Vec2};

pub(crate) const TABS: Rect = Rect {
    min: Vec2::new(40.0, 180.0),
    max: Vec2::new(330.0, 950.0),
};
pub(crate) const GRID: Rect = Rect {
    min: Vec2::new(350.0, 180.0),
    max: Vec2::new(1268.0, 950.0),
};
/// The title and the counts over the tabs.
pub(crate) const HEAD: Rect = corners(60.0, 70.0, 1860.0, 172.0);
pub(crate) const PER_ROW: usize = 6;
/// The rarity over a row.
pub(crate) const LABEL: f32 = 28.0;
