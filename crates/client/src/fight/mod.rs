//! The fight screen: the board and its cards, bars and buttons, question bar (the log is the journal, `screens::journal`).

pub mod badge;
pub mod board;
pub mod chain_mark;
pub mod hand;
pub mod hud;
mod outcome_scene;
pub mod phases;
pub mod piles;
pub(crate) mod prompt;
pub mod state_mark;
pub mod sync;

use crate::Playing;
use crate::layout::Layout;
use bevy::prelude::*;

/// True the first time and each time the layout changed: what is put on screen once is put again.
pub fn relaid(fight: Res<Playing>, mut seen: Local<Option<Layout>>) -> bool {
    seen.replace(fight.layout) != Some(fight.layout)
}

/// Removes what the previous layout put.
pub(crate) fn clear<T: Component>(commands: &mut Commands, old: &Query<Entity, With<T>>) {
    for e in old {
        commands.entity(e).despawn();
    }
}
