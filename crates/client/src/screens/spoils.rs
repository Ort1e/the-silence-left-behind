//! What a beaten elite left, on its reward screen: its piece's picture and name grow in, with a sound.

use crate::layout::frame as layout;
use crate::layout::sizes;
use crate::look::icons::Icons;
use crate::look::theme::{self, text};
use crate::motion;
use crate::motion::tween::ease;
use crate::sound::Sound;
use crate::{Playing, Step, place};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::Spoils;
use presenter::{Cue, Screen};

/// Seconds to its full size.
const GROW: f32 = 0.5;

#[derive(Component)]
pub struct Chip;

/// The time the reward screen has been up: kept here, a redraw doesn't start it again.
#[derive(Default)]
struct Since {
    secs: f32,
    heard: bool,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, grow.in_set(Step::Draw));
}

pub(super) fn chip(c: &mut ChildSpawnerCommands, icons: &Icons, spoils: &Spoils) {
    let row = Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::FlexEnd,
        column_gap: px(sizes::SPACE_S),
        ..place(layout::spoils())
    };
    let hidden = UiTransform::from_scale(Vec2::ZERO);
    c.spawn((Chip, row, hidden, Pickable::IGNORE))
        .with_children(|c| {
            if let Some(icon) = spoils.icon {
                c.spawn(icons.node(icon, 56.0, theme::GLOW));
            }
            c.spawn(text(spoils.words.clone(), theme::BODY, theme::GLOW));
        });
}

fn grow(
    time: Res<Time>,
    fight: Res<Playing>,
    mut since: Local<Since>,
    mut q: Query<&mut UiTransform, With<Chip>>,
    sound: Option<NonSend<Sound>>,
) {
    if fight.screen() != Some(Screen::Reward) || q.is_empty() {
        *since = Since::default();
        return;
    }
    since.secs += time.delta_secs();
    if !since.heard {
        since.heard = true;
        if let Some(sound) = sound {
            sound.play(Cue::Summon, fight.loudness());
        }
    }
    let grown = if fight.playback.is_instant() || motion::reduced() {
        1.0
    } else {
        ease(since.secs / GROW)
    };
    for mut transform in &mut q {
        transform.set_if_neq(UiTransform::from_scale(Vec2::splat(grown)));
    }
}
