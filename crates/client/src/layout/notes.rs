//! Where the patch notes sit.

use bevy::math::{Rect, Vec2};

/// The notes, scrolled: wide, then phone.
pub(crate) const PAGE: Rect = Rect {
    min: Vec2::new(260.0, 170.0),
    max: Vec2::new(1660.0, 890.0),
};
pub(crate) const PHONE_PAGE: Rect = Rect {
    min: Vec2::new(10.0, 78.0),
    max: Vec2::new(1160.0, 478.0),
};
