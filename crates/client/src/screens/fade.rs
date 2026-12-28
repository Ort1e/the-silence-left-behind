//! From one screen to the next, and from one page of an event to the next: the new one comes out of the dark. It
//! never stops a click.

use crate::look::backdrop::whole;
use crate::look::theme;
use crate::look::z;
use crate::{Playing, Step};
use bevy::prelude::*;
use presenter::Screen;
use presenter::view::EventStopView;

const SECONDS: f32 = 0.25;

/// The cover over everything.
#[derive(Component)]
pub struct Cover;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn)
        .add_systems(Update, fade.in_set(Step::Draw));
}

fn spawn(mut commands: Commands) {
    commands.spawn((
        Cover,
        whole(),
        BackgroundColor(theme::BACKGROUND.with_alpha(0.0)),
        GlobalZIndex(z::FADE),
        Pickable::IGNORE,
    ));
}

fn fade(
    time: Res<Time>,
    fight: Res<Playing>,
    mut seen: Local<Option<(Screen, usize)>>,
    mut q: Query<&mut BackgroundColor, With<Cover>>,
) {
    let screen = fight.screen().unwrap_or(Screen::Fight);
    // A page turns once its roll has been shown.
    let page = match (fight.playback.roll(), screen) {
        (None, Screen::Event) => event_depth(&fight),
        _ => 0,
    };
    let new = seen
        .replace((screen, page))
        .is_some_and(|s| s != (screen, page));
    for mut back in &mut q {
        let alpha = if fight.playback.is_instant() {
            0.0
        } else if new {
            1.0
        } else {
            (back.0.alpha() - time.delta_secs() / SECONDS).max(0.0)
        };
        back.set_if_neq(BackgroundColor(theme::BACKGROUND.with_alpha(alpha)));
    }
}

fn event_depth(f: &crate::state::Fight) -> usize {
    match EventStopView::of(&f.session) {
        Some(EventStopView::Choose { scene, .. } | EventStopView::Done { scene, .. }) => {
            scene.depth
        }
        _ => 0,
    }
}
