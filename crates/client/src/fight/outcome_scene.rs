//! The scene behind "Victory!" and "Defeat.": the boss's own after a boss, else the moment's.

use crate::layout;
use crate::look::theme;
use crate::look::z;
use crate::place;
use crate::screens::scene;
use crate::state::Fight;
use bevy::ecs::system::EntityCommands;
use bevy::prelude::*;
use presenter::Outcome;
use presenter::scene::moments;
use presenter::view::SceneView;

/// Over the whole board; the caller marks it to go with its banner.
pub(super) fn spawn<'a>(
    commands: &'a mut Commands,
    f: &Fight,
    outcome: Outcome,
) -> EntityCommands<'a> {
    let boss = f.session.bout.table().and_then(|g| g.boss_id());
    let id = match (outcome, boss) {
        (_, Some(boss)) => boss,
        (Outcome::Won, None) => moments::FIGHT_WON,
        (Outcome::Lost, None) => moments::FIGHT_LOST,
    };
    let picture = SceneView::of(&f.session, id);
    let lights = theme::run_lights(&f.session);
    let light = if boss.is_some() {
        lights.boss
    } else {
        lights.fight
    };
    let screen = Rect::from_corners(Vec2::ZERO, layout::TABLE.screen);
    let mut over = commands.spawn((
        Node {
            overflow: Overflow::clip(),
            ..place(screen)
        },
        BackgroundColor(light),
        GlobalZIndex(z::PROMPT_END - 1),
    ));
    over.with_children(|c| scene::parts(c, &picture));
    over
}
