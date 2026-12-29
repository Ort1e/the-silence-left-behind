//! How tall a button is.

/// A button's height: a bar's, or a taller action's.
pub fn height(tall: bool) -> f32 {
    if tall { 76.0 } else { 54.0 }
}
