//! The clock of a frame: shows the events that are due, with their effects and sounds.

use crate::layout::Effect;
use crate::look::icons::Icons;
use crate::motion::effects::{self, Acts, Passing};
use crate::sound::Sound;
use crate::{Playing, Step, stage};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, tick.in_set(Step::Tick));
}

/// What the effects are started on, and cleared from.
#[derive(SystemParam)]
struct Effects<'w, 's> {
    commands: Commands<'w, 's>,
    acts: ResMut<'w, Acts>,
    passing: Query<'w, 's, Entity, With<Passing>>,
}

fn tick(
    time: Res<Time>,
    mut fight: ResMut<Playing>,
    on: Effects,
    icons: Res<Icons>,
    sound: Option<NonSend<Sound>>,
) {
    let Effects {
        mut commands,
        mut acts,
        passing,
    } = on;
    fight.tick(time.elapsed_secs_f64());
    fight.watch_tick(time.elapsed_secs_f64());
    fight.tutorial_tick();
    let (cut, effects, cues) = fight.playback.take_effects();
    if cut {
        effects::clear(&mut commands, &mut acts, &passing);
    }
    let voice = fight.session.voice();
    let pace = stage::pace(fight.session.speed, fight.playback.stage().turn) as f32;
    for e in effects {
        let layout = fight.layout;
        if let Effect::Entrance { id, .. } = &e {
            effects::entrance(&mut commands, &fight, id, pace);
        }
        effects::start(&mut commands, &mut acts, (&icons, voice, layout), e, pace);
    }
    // The most important sound of the frame is heard.
    if let (Some(cue), Some(sound)) = (cues.into_iter().max(), sound) {
        sound.play(cue, fight.loudness());
    }
}
