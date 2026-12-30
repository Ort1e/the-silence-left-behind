//! Where the parts of the gear screen sit.

use bevy::math::{Rect, Vec2};

/// The title and what the marks say.
pub(crate) const HEAD: Rect = Rect {
    min: Vec2::new(40.0, 78.0),
    max: Vec2::new(1268.0, 168.0),
};
/// A button per traveler.
pub(crate) const TABS: Rect = Rect {
    min: Vec2::new(40.0, 174.0),
    max: Vec2::new(1268.0, 226.0),
};
/// The pieces, a column per slot, then the sets.
pub(crate) const PIECES: Rect = Rect {
    min: Vec2::new(40.0, 236.0),
    max: Vec2::new(1268.0, 950.0),
};
/// A piece's box.
pub(crate) const PIECE: Vec2 = Vec2::new(382.0, 84.0);
