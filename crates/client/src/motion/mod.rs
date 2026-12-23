//! What moves: cards gliding, attacks and numbers, the aiming arrow.

pub mod anim;
pub mod arrow;
pub mod effects;
pub mod tween;

use crate::look::flags;
use bevy::prelude::*;

/// The reduced motion option, followed each frame: no shake, slide or pulse.
pub fn reduced() -> bool {
    flags::reduced()
}

pub fn follow_reduced_motion(fight: Res<crate::Playing>) {
    flags::set_reduced(fight.session.settings().reduced_motion);
}

/// Where a pulse is in its beat, 0 to 1: steady when motion is reduced.
pub fn pulse(secs: f32) -> f32 {
    if reduced() {
        1.0
    } else {
        0.5 + 0.5 * (secs * 5.0).sin()
    }
}
