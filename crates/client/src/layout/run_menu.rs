//! Where the run menu's panel sits.

use bevy::math::{Rect, Vec2};

/// The open panel, under the button.
pub(crate) const PANEL: Rect = Rect {
    min: Vec2::new(1596.0, 84.0),
    max: Vec2::new(1896.0, 494.0),
};
