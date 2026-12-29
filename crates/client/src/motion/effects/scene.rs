//! The scene behind a boss's title card: over the whole board, fading with it.

use super::Passing;
use crate::layout;
use crate::look::theme;
use crate::look::z;
use crate::motion::tween::Pose;
use crate::screens::scene;
use crate::stage::ENTRANCE_SECONDS;
use crate::state::Fight;
use bevy::prelude::*;
use presenter::view::SceneView;

/// The root of that scene, which passes like the card over it.
#[derive(Component)]
pub struct EntranceScene;

/// Lays the scene of the boss `id` under its title card.
pub fn entrance(commands: &mut Commands, f: &Fight, id: &str, pace: f32) {
    let size = layout::TABLE.screen;
    let at = Pose {
        center: size / 2.0,
        angle: 0.0,
        scale: 1.0,
    };
    let picture = SceneView::of(&f.session, id);
    let mut over = commands.spawn((
        EntranceScene,
        Passing {
            hold: 0.7,
            ..Passing::new((at, at), size, ENTRANCE_SECONDS * pace, true)
        },
        Node {
            position_type: PositionType::Absolute,
            width: px(size.x),
            height: px(size.y),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(theme::run_lights(&f.session).boss),
        GlobalZIndex(z::BANNER - 1),
        UiTransform::IDENTITY,
        Pickable::IGNORE,
    ));
    over.with_children(|c| scene::parts(c, &picture));
}
