//! Where the parts of the help screen sit.

use crate::layout::part::corners;
use bevy::math::Rect;

/// The keys and the controller, the pointer (the title is `frame::title_at`).
pub(crate) struct Places {
    pub keys: Option<(Rect, Rect)>,
    pub pointer: Rect,
}

pub(crate) const WIDE: Places = Places {
    keys: Some((
        corners(40.0, 150.0, 940.0, 710.0),
        corners(980.0, 150.0, 1880.0, 710.0),
    )),
    pointer: corners(40.0, 720.0, 1880.0, 890.0),
};

pub(crate) const PHONE: Places = Places {
    keys: None,
    pointer: corners(10.0, 78.0, 1160.0, 478.0),
};
