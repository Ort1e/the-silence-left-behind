//! Where the parts of the help screen sit: the keys and the controller, the pointer (the title is
//! `frame::title_at`).

use crate::layout::part::corners;
use bevy::math::Rect;

pub(crate) const KEYS: Rect = corners(40.0, 150.0, 940.0, 710.0);
pub(crate) const PAD: Rect = corners(980.0, 150.0, 1880.0, 710.0);
pub(crate) const POINTER: Rect = corners(40.0, 720.0, 1880.0, 890.0);
