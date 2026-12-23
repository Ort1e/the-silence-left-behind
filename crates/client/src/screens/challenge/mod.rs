//! Mirror Bot's screens: the records, the comparison of one, and the controls of its replay.

pub mod over;
pub mod records;
pub(super) mod watch;

use crate::{Playing, Step};
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_plugins(watch::plugin)
        .add_systems(Update, mirror.in_set(Step::Tick));
}

/// Mirror Bot plays beside the game; the screens are drawn again only when it is done with a run.
fn mirror(mut fight: ResMut<Playing>) {
    if fight.session.mirror_busy() {
        fight.bypass_change_detection().play_mirror();
    }
}
