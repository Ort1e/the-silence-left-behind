//! Where the patch notes sit.

use bevy::math::{Rect, Vec2};

/// The notes, scrolled.
pub(crate) const PAGE: Rect = Rect {
    min: Vec2::new(260.0, 170.0),
    max: Vec2::new(1660.0, 890.0),
};
