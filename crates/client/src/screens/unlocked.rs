//! The traveler a run's end brings: their portrait and title grow into the screen once the end's jingle is
//! over, with a sound of their own.

use super::travelers::medal;
use crate::layout::event as layout;
use crate::layout::sizes;
use crate::look::icons::Icons;
use crate::look::theme::{self, text};
use crate::motion;
use crate::motion::tween::ease;
use crate::sound::Sound;
use crate::{Playing, Step, place};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::Met;
use presenter::{Cue, Screen};

/// Seconds on the screen before the traveler comes, then to their full size.
const WAIT: f32 = 0.8;
const GROW: f32 = 0.5;

#[derive(Component)]
pub struct Arrival;

/// The time the end screen has been up: kept here, a redraw doesn't start it again.
#[derive(Default)]
struct Since {
    secs: f32,
    heard: bool,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, arrive.in_set(Step::Draw));
}

pub(super) fn arrival(c: &mut ChildSpawnerCommands, icons: &Icons, met: &Met) {
    let [r, g, b] = met.tint;
    let column = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: px(sizes::SPACE_XS),
        ..place(layout::arrival())
    };
    let hidden = UiTransform::from_scale(Vec2::ZERO);
    c.spawn((Arrival, column, hidden, Pickable::IGNORE))
        .with_children(|c| {
            let size = 170.0;
            medal(c, icons, met.portrait, size, Color::srgb_u8(r, g, b));
            c.spawn(text(met.title.clone(), theme::TITLE, theme::GLOW));
        });
}

fn arrive(
    time: Res<Time>,
    fight: Res<Playing>,
    mut since: Local<Since>,
    mut q: Query<&mut UiTransform, With<Arrival>>,
    sound: Option<NonSend<Sound>>,
) {
    if fight.screen() != Some(Screen::RunOver) {
        *since = Since::default();
        return;
    }
    since.secs += time.delta_secs();
    if !since.heard && since.secs >= WAIT && !q.is_empty() {
        since.heard = true;
        if let Some(sound) = sound {
            sound.play(Cue::Summon, fight.loudness());
        }
    }
    let grown = if fight.playback.is_instant() || motion::reduced() {
        1.0
    } else {
        ease((since.secs - WAIT) / GROW)
    };
    for mut transform in &mut q {
        let wanted = UiTransform::from_scale(Vec2::splat(grown));
        transform.set_if_neq(wanted);
    }
}
