//! The traveler's page of the Power tree: a button a power, then the root and the branches as cards. A click picks
//! one, the ActionBar chooses it; the card taken into use swells (`stats::settle`).

use super::stats::{Stat, WIDTH};
use crate::input::Clickable;
use crate::look::button::button_node;
use crate::look::hit_box;
use crate::look::theme::{self, text};
use crate::target::{Go, RunGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::{BranchCard, StatsView, TreeView};

pub fn draw(c: &mut ChildSpawnerCommands, v: &StatsView, tree: &TreeView) {
    let size = theme::SCREEN;
    c.spawn(text(v.tree_button.clone(), size, theme::selected()));
    let row = Node {
        flex_wrap: FlexWrap::Wrap,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Stretch,
        align_self: AlignSelf::Stretch,
        column_gap: px(20.0),
        row_gap: px(8.0),
        ..default()
    };
    c.spawn((row.clone(), Pickable::IGNORE)).with_children(|c| {
        for (i, (name, shown)) in tree.tabs.iter().enumerate() {
            let go = Target::Screen(Go::Run(RunGo::TreePower(i)));
            let color = if *shown {
                theme::selected()
            } else {
                theme::MUTED
            };
            c.spawn(button_node(go))
                .with_child(text(name.clone(), theme::BODY, color));
        }
    });
    c.spawn((row, Pickable::IGNORE)).with_children(|c| {
        for (i, branch) in tree.cards.iter().enumerate() {
            card(c, (i, WIDTH), branch);
        }
    });
    c.spawn(text(v.note.clone(), theme::BODY_S, theme::MUTED));
}

/// Its name and cost, what it does, and whether it is in use or what it waits for.
fn card(c: &mut ChildSpawnerCommands, (i, width): (usize, f32), v: &BranchCard) {
    let used = v.state.as_ref().is_some_and(|s| s.1);
    let edge = if v.picked {
        theme::selected()
    } else if used {
        theme::GLOW
    } else {
        theme::PANEL_EDGE
    };
    let mut card = c.spawn((
        Stat(i),
        Node {
            width: px(width),
            flex_direction: FlexDirection::Column,
            row_gap: px(6.0),
            padding: px(12.0).all(),
            border: px(3.0).all(),
            border_radius: BorderRadius::all(px(12.0)),
            ..default()
        },
        UiTransform::default(),
        BackgroundColor(theme::PANEL),
        BorderColor::all(edge),
        hit_box::Edge(edge),
    ));
    if v.open {
        card.insert(Clickable(Target::Screen(Go::Run(RunGo::TreeBranch(i)))));
    }
    card.with_children(|c| {
        c.spawn(text(v.title.clone(), theme::TITLE, theme::TEXT));
        c.spawn(text(v.cost.clone(), theme::BODY_S, theme::MUTED));
        c.spawn(text(v.text.clone(), theme::BODY_S, theme::TEXT));
        if let Some((line, used)) = &v.state {
            let color = if *used { theme::GLOW } else { theme::MUTED };
            c.spawn(text(line.clone(), theme::BODY_S, color));
        }
    });
}
