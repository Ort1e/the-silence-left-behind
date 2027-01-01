//! Where the parts of the collection sit: the title and the counts over the book.

use crate::layout::part::corners;
use bevy::math::Rect;

/// The title and the counts over the book.
pub(crate) const HEAD: Rect = corners(60.0, 70.0, 1860.0, 172.0);
pub(crate) const PER_ROW: usize = 6;
/// The rarity over a row.
pub(crate) const LABEL: f32 = 28.0;
