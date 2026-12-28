//! A choice as a card to weigh: its label, one row per effect (an icon and words in the role's color), a roll as a
//! two-part bar. The whole card is clicked; gold when pointed, dashed when refused.

use super::odds;
use crate::input::{Clickable, Hover};
use crate::layout::event as layout;
use crate::layout::sizes;
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::shrink::Shrink;
use crate::look::theme::{self, text};
use crate::state::Fight;
use crate::target::{Go, RunGo, Target};
use crate::{Draw, Playing, place};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::{ChoiceOption, EffectRole, EffectRow};

/// A choice's card.
#[derive(Component)]
pub struct Choice;

/// A dash of a refused card's edge.
const DASH: f32 = 14.0;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, paint.in_set(Draw::Buttons));
}

/// The card a choice names, the first of its rows' and of its roll's.
pub(super) fn card(choice: &ChoiceOption) -> Option<presenter::CardId> {
    let odds = choice.odds.iter().flat_map(|o| o.good.iter().chain(&o.bad));
    let mut rows = choice.rows.iter().chain(odds);
    rows.find_map(|row| row.card.as_ref().map(|c| c.id))
}

pub(super) fn draw(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    (i, count): (usize, usize),
    choice: &ChoiceOption,
) {
    let l = f.layout;
    let at = layout::choice(l, i, count);
    let refused = choice.refused.is_some();
    let pad = l.pick(sizes::SPACE_M, sizes::SPACE_S);
    let node = Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(l.pick(sizes::SPACE_S, 2.0)),
        padding: px(pad).all(),
        overflow: Overflow::clip(),
        ..panel::node(at)
    };
    let fill = if refused {
        theme::CARD_DIM
    } else {
        theme::PANEL
    };
    c.spawn((
        node,
        Choice,
        Clickable(Target::Screen(Go::Run(RunGo::EventChoice(i)))),
        BackgroundColor(fill.with_alpha(0.94)),
        BorderColor::all(resting(refused)),
        Shrink,
    ))
    .with_children(|c| {
        let size = l.pick(theme::TITLE, theme::BODY_S);
        let color = if refused { theme::MUTED } else { theme::TEXT };
        c.spawn(text(choice.label.clone(), size, color));
        rows(c, f, icons, &choice.rows, refused);
        if let Some(view) = &choice.odds {
            odds::sides(c, f, icons, view, refused);
        }
        for (line, color) in [
            (&choice.refused, theme::MUTED),
            (&choice.kills, theme::error()),
        ] {
            if let Some(line) = line {
                let size = l.pick(theme::BODY_S, theme::SMALL);
                c.spawn(text(line.clone(), size, color));
            }
        }
        if refused {
            dashes(c, at.size());
        }
    });
}

pub(super) fn color(role: EffectRole) -> Color {
    match role {
        EffectRole::Cost => theme::error(),
        EffectRole::Curse => theme::CURSE,
        EffectRole::Gain => theme::selected(),
        EffectRole::Neutral => theme::MUTED,
        EffectRole::GoesOn => theme::FOCUS,
    }
}

pub(super) fn rows(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    rows: &[EffectRow],
    refused: bool,
) {
    let l = f.layout;
    let side = l.pick(30.0, 22.0);
    for row in rows {
        let color = if refused {
            theme::MUTED
        } else {
            color(row.role)
        };
        let line = Node {
            align_items: AlignItems::Center,
            column_gap: px(sizes::SPACE_S),
            // Words that rounding sets past their row by a pixel would be taken for a spill, and shrunk.
            padding: UiRect::right(px(sizes::SPACE_XS)),
            ..default()
        };
        c.spawn((line, Pickable::IGNORE)).with_children(|c| {
            let chip = Node {
                width: px(side),
                height: px(side),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(6.0)),
                ..default()
            };
            c.spawn((
                chip,
                BackgroundColor(color.with_alpha(0.18)),
                Pickable::IGNORE,
            ))
            .with_child(icons.node(row.icon, side * 0.7, color));
            let words = Node {
                flex_grow: 1.0,
                flex_basis: px(0.0),
                min_width: px(0.0),
                ..default()
            };
            let size = l.pick(theme::BODY_S, theme::SMALL);
            c.spawn((words, text(row.text.clone(), size, color)));
        });
    }
}

fn resting(refused: bool) -> Color {
    // A refused card's edge is its dashes.
    if refused {
        Color::NONE
    } else {
        theme::PANEL_EDGE
    }
}

/// The dashed edge of a card that can't be taken: a shape, not only a color.
fn dashes(c: &mut ChildSpawnerCommands, size: Vec2) {
    let step = DASH * 2.0;
    let edge = theme::EDGE;
    // Children are placed inside the (unpainted) border.
    let size = size - Vec2::splat(2.0 * edge);
    let along = (0..(size.x / step) as usize).map(|i| (i as f32 * step + DASH * 0.5, true));
    let down = (0..(size.y / step) as usize).map(|i| (i as f32 * step + DASH * 0.5, false));
    for (at, across) in along.chain(down) {
        for far in [false, true] {
            let r = match across {
                true => {
                    let y = if far { size.y - edge } else { 0.0 };
                    Rect::new(at, y, at + DASH, y + edge)
                }
                false => {
                    let x = if far { size.x - edge } else { 0.0 };
                    Rect::new(x, at, x + edge, at + DASH)
                }
            };
            c.spawn((
                place(r),
                BackgroundColor(theme::PANEL_EDGE),
                Pickable::IGNORE,
            ));
        }
    }
}

fn paint(
    fight: Res<Playing>,
    hover: Res<Hover>,
    mut q: Query<(&Clickable, &mut BorderColor), With<Choice>>,
) {
    for (c, mut border) in &mut q {
        let Target::Screen(go) = c.0 else { continue };
        let open = fight.can(go);
        let color = match open && hover.0 == Some(c.0) {
            true => theme::GLOW,
            false => resting(!open),
        };
        border.set_if_neq(BorderColor::all(color));
    }
}
