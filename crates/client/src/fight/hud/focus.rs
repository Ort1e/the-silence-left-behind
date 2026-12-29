//! The part of the board the tutorial's step talks about, outlined.

use crate::Playing;
use crate::layout;
use crate::layout::run_bar;
use crate::look::theme;
use crate::look::z;
use crate::place;
use crate::target::Row;
use bevy::prelude::*;
use presenter::Focus;
use presenter::Who;
use presenter::intent::Pile;

#[derive(Component)]
pub(super) struct Outline;

fn rect(focus: Focus) -> Rect {
    match focus {
        Focus::EnemyLife => run_bar::info(run_bar::Info::Enemy),
        Focus::Hand => layout::TABLE.hand,
        Focus::Monsters => layout::row(Who::Player, Row::Monsters),
        Focus::Vestiges => layout::pile(Pile::Extra),
    }
    .inflate(6.0)
}

pub(super) fn focus(
    fight: Res<Playing>,
    mut commands: Commands,
    old: Query<Entity, With<Outline>>,
    mut shown: Local<Option<Focus>>,
) {
    let f = &fight.0;
    let now = (f.screen().is_none() && !f.playback.playing())
        .then(|| f.session.tutorial_focus())
        .flatten();
    if *shown == now {
        return;
    }
    for e in &old {
        commands.entity(e).despawn();
    }
    if let Some(focus) = now {
        commands.spawn((
            Outline,
            Node {
                border: px(4.0).all(),
                border_radius: BorderRadius::all(px(theme::RADIUS_PANEL)),
                ..place(rect(focus))
            },
            BorderColor::all(theme::GLOW),
            GlobalZIndex(z::CHAIN_MARK),
            Pickable::IGNORE,
        ));
    }
    *shown = now;
}
