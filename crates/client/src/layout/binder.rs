//! Where the parts of the gear screen sit: the title and what the marks say over the book.

use bevy::math::{Rect, Vec2};

/// The title and what the marks say.
pub(crate) const HEAD: Rect = Rect {
    min: Vec2::new(40.0, 78.0),
    max: Vec2::new(1268.0, 168.0),
};
/// A piece's box at least this tall.
pub(crate) const PIECE: Vec2 = Vec2::new(382.0, 84.0);
