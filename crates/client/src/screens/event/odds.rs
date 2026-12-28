//! Chances are seen: a two-part bar with both percents, both results under it. When a choice is taken, its roll has
//! a moment: a mark runs along the bar and stops on the side that came up. Any click or key skips it.

use super::{choice, head};
use crate::layout::event as layout;
use crate::layout::sizes;
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::shrink::Shrink;
use crate::look::theme::{self, centered};
use crate::state::{Fight, Roll};
use crate::target::Target;
use crate::{Playing, Step, place};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::OddsView;

/// Seconds the mark runs, then stays.
const RUNS: f32 = 1.0;
const STAYS: f32 = 0.5;

/// The mark that runs along the bar, to where it stops (0 to 1 of the bar).
#[derive(Component)]
struct Mark(f32);

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, run.in_set(Step::Tick));
}

fn bar(c: &mut ChildSpawnerCommands, f: &Fight, percent: u8, mark: Option<f32>, refused: bool) {
    let l = f.layout;
    let height = match mark {
        Some(_) => l.pick(56.0, 44.0),
        None => l.pick(28.0, 22.0),
    };
    let row = Node {
        height: px(height),
        column_gap: px(sizes::SPACE_XS),
        flex_shrink: 0.0,
        align_self: AlignSelf::Stretch,
        ..default()
    };
    c.spawn((row, Pickable::IGNORE)).with_children(|c| {
        let sides = [
            (percent, theme::selected()),
            (100_u8.saturating_sub(percent), theme::CURSE),
        ];
        for (share, color) in sides {
            let segment = Node {
                flex_grow: f32::from(share),
                flex_basis: px(0.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(6.0)),
                ..default()
            };
            let color = if refused { theme::MUTED } else { color };
            let size = l.pick(theme::BODY_S, theme::SMALL);
            c.spawn((segment, BackgroundColor(color), Pickable::IGNORE))
                .with_child(centered(format!("{share}%"), size, theme::DARK_TEXT));
        }
        if let Some(stop) = mark {
            let node = Node {
                position_type: PositionType::Absolute,
                left: percent_of(0.0),
                top: px(-8.0),
                width: px(8.0),
                height: px(height + 16.0),
                border_radius: BorderRadius::all(px(4.0)),
                ..default()
            };
            c.spawn((
                node,
                Mark(stop),
                BackgroundColor(theme::TEXT),
                Pickable::IGNORE,
            ));
        }
    });
}

fn percent_of(share: f32) -> Val {
    Val::Percent(share * 100.0)
}

/// The bar and both results, side by side.
fn both(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    (view, mark): (&OddsView, Option<f32>),
    refused: bool,
) {
    bar(c, f, view.percent, mark, refused);
    let row = Node {
        column_gap: px(sizes::SPACE_S),
        align_self: AlignSelf::Stretch,
        ..default()
    };
    c.spawn((row, Pickable::IGNORE)).with_children(|c| {
        for side in [&view.good, &view.bad] {
            let column = Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(sizes::SPACE_XS),
                flex_grow: 1.0,
                flex_basis: px(0.0),
                min_width: px(0.0),
                ..default()
            };
            c.spawn((column, Pickable::IGNORE))
                .with_children(|c| choice::rows(c, f, icons, side, refused));
        }
    });
}

/// A choice's roll, on its card.
pub(super) fn sides(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    view: &OddsView,
    refused: bool,
) {
    both(c, f, icons, (view, None), refused);
}

/// The roll on screen: the bar alone over the scene. A click anywhere skips it.
pub(super) fn draw(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    (name, roll): (&str, &Roll),
) {
    let l = f.layout;
    head(c, f, (name, ""));
    let node = Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(sizes::SPACE_M),
        padding: px(sizes::SPACE_M).all(),
        overflow: Overflow::clip(),
        ..panel::node(layout::roll(l))
    };
    // The middle of the side that came up.
    let good = f32::from(roll.odds.percent) / 100.0;
    let stop = if roll.good {
        good / 2.0
    } else {
        (1.0 + good) / 2.0
    };
    c.spawn((
        node,
        BackgroundColor(theme::PANEL.with_alpha(0.94)),
        BorderColor::all(theme::PANEL_EDGE),
        Shrink,
        Pickable::IGNORE,
    ))
    .with_children(|c| both(c, f, icons, (&roll.odds, Some(stop)), false));
    let all = Rect::from_corners(Vec2::ZERO, l.screen());
    c.spawn((place(all), crate::input::Clickable(Target::Skip)));
}

/// Moves the mark, then ends the roll.
fn run(
    time: Res<Time>,
    mut fight: ResMut<Playing>,
    mut marks: Query<(&Mark, &mut Node)>,
    mut spent: Local<f32>,
) {
    if fight.playback.roll().is_none() {
        *spent = 0.0;
        return;
    }
    *spent += time.delta_secs();
    if *spent >= RUNS + STAYS {
        fight.end_roll();
        return;
    }
    let t = (*spent / RUNS).min(1.0);
    for (mark, mut node) in &mut marks {
        // Two passes over the bar, slowing down onto the stop.
        let ease = 1.0 - (1.0 - t).powi(3);
        let run = ease * (2.0 + mark.0);
        let back = (run % 2.0 - 1.0).abs();
        let at = if t >= 1.0 { mark.0 } else { 1.0 - back };
        node.left = percent_of(at);
    }
}
