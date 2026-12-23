//! How tall a button is.

use crate::layout::{Layout, sizes};

/// A button's height in a frame: 54 (bars) to 76 (actions) wide, at least a finger on the phone.
pub fn height(layout: Layout, tall: bool) -> f32 {
    match (layout, tall) {
        (Layout::Wide, false) => 54.0,
        (Layout::Wide, true) => 76.0,
        (Layout::Compact, _) => sizes::TOUCH_MIN,
    }
}
