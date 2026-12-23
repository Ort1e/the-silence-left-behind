//! The controls of Mirror Bot's replay: where the player's buttons are in a fight, along the bottom elsewhere.

use crate::layout::watch::{BAR, PHONE_BAR};
use crate::look::button::button;
use crate::look::theme::{self, text};
use crate::look::z;
use crate::state::Fight;
use crate::target::{Go, Target, Watch};
use crate::{Playing, Step, changed, place};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Speed;
use presenter::view::WatchView;

#[derive(Component)]
struct Bar;

/// The tag on a card Mirror Bot takes.
#[derive(Component)]
pub struct PickTag;

/// Over the card at `r` of an offer, once the bot has chosen: a bright frame and a tag on its pick, the others
/// dimmed.
pub fn mark(c: &mut ChildSpawnerCommands, f: &Fight, r: Rect, picked: bool) {
    let v = WatchView::of(&f.session);
    if !v.pick_shown {
        return;
    }
    let node = Node {
        border: px(if picked { 6.0 } else { 0.0 }).all(),
        border_radius: BorderRadius::all(px(9.0)),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::End,
        ..place(r)
    };
    let shade = match picked {
        true => Color::NONE,
        false => Color::BLACK.with_alpha(0.65),
    };
    let edge = BorderColor::all(theme::selected());
    c.spawn((node, BackgroundColor(shade), edge, Pickable::IGNORE))
        .with_children(|c| {
            if !picked {
                return;
            }
            let strip = Node {
                justify_content: JustifyContent::Center,
                padding: px(4.0).all(),
                ..default()
            };
            let back = BackgroundColor(theme::selected());
            c.spawn((PickTag, strip, back, Pickable::IGNORE))
                .with_child(text(v.bot_pick, theme::BODY, theme::BACKGROUND));
        });
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, show.run_if(changed).in_set(Step::Draw));
}

fn show(fight: Res<Playing>, mut commands: Commands, old: Query<Entity, With<Bar>>) {
    for e in &old {
        commands.entity(e).despawn();
    }
    let f: &Fight = &fight;
    // A "Show me" has its own button among the fight's (`fight::hud`).
    if !f.replay_shown() {
        return;
    }
    let fighting = f.screen().is_none();
    let area = if fighting {
        f.layout.table().side_buttons
    } else {
        f.layout.pick(BAR, PHONE_BAR)
    };
    let node = Node {
        flex_wrap: FlexWrap::Wrap,
        align_content: AlignContent::Center,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        column_gap: px(8.0),
        row_gap: px(7.0),
        ..place(area)
    };
    let v = WatchView::of(&f.session);
    let pause = match f.replay.paused() {
        true => v.resume,
        false => v.pause,
    };
    let speed = match f.replay.speed() {
        Speed::Slow => v.slow,
        Speed::Fast => v.fast,
        Speed::Normal | Speed::Manual => v.normal,
    };
    commands
        .spawn((
            Bar,
            node,
            BackgroundColor(theme::PANEL),
            GlobalZIndex(z::WATCH_BAR),
        ))
        .with_children(|c| {
            // A fight's question bar says it already.
            if !fighting && !f.layout.compact() {
                c.spawn(text(v.watching, theme::BODY, theme::MUTED));
            }
            let skip = fighting.then_some((v.skip, Watch::Skip));
            let all = [(pause, Watch::Pause), (speed, Watch::Speed)];
            let stop = (v.stop, Watch::Stop);
            let shown: Vec<_> = all.into_iter().chain(skip).chain([stop]).collect();
            for (label, w) in shown {
                let target = Target::Screen(Go::Watch(w));
                button(c, &label, target, theme::BODY);
            }
        });
}
