//! The sound of the pointer coming on something that answers a click.

use crate::input::Hover;
use crate::sound::Sound;
use crate::target::Target;
use crate::{Playing, Step};
use bevy::prelude::*;
use presenter::Cue;

/// Seconds between two sounds, at least.
const APART: f32 = 0.06;
/// Off a target for less than this is still on it: a click may rebuild what it was on.
const AWAY: f32 = 0.15;

/// What the pointer was last on.
#[derive(Debug, Default)]
pub struct Last {
    on: Option<Target>,
    seen: f32,
    played: f32,
}

impl Last {
    /// The pointer is on `target` now: is that heard?
    pub fn heard(&mut self, target: Option<Target>, now: f32) -> bool {
        if now - self.seen > AWAY {
            self.on = None;
        }
        if target.is_none() {
            return false;
        }
        self.seen = now;
        if self.on == target {
            return false;
        }
        self.on = target;
        if now - self.played < APART {
            return false;
        }
        self.played = now;
        true
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, hover.in_set(Step::Draw));
}

fn hover(
    time: Res<Time>,
    hover: Res<Hover>,
    fight: Res<Playing>,
    mut last: Local<Last>,
    sound: Option<NonSend<Sound>>,
) {
    if let Some(sound) = &sound {
        sound.set_music(fight.music_loudness());
    }
    let heard = last.heard(hover.0, time.elapsed_secs());
    let answers = hover.0.is_some_and(|t| fight.answers(t));
    if let (true, true, Some(sound)) = (heard && answers, fight.picking.drag().is_none(), sound) {
        sound.play(Cue::Hover, fight.loudness());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heard_once_per_target() {
        let mut l = Last::default();
        let (a, b) = (Some(Target::Mute), Some(Target::EndTurn));
        assert!(l.heard(a, 1.0) && !l.heard(a, 1.1));
        // Gone for a frame: the thing under the pointer was rebuilt.
        assert!(!l.heard(None, 1.2) && !l.heard(a, 1.21));
        assert!(l.heard(b, 1.3), "another one");
        assert!(!l.heard(a, 1.32), "too soon");
        assert!(!l.heard(None, 2.0) && l.heard(a, 2.1), "back later");
    }
}
