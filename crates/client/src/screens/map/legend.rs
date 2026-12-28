//! What the colours and icons of the map's nodes mean.

use super::nodes::fill;
use crate::look::icons::Icons;
use crate::look::theme::{self, text};
use crate::state::Fight;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Icon;
use presenter::NodeKind;
use presenter::text::Help;

/// The legend's box: its rows stay inside (`tests/every_screen`).
#[derive(Component)]
pub struct Legend;

pub(super) fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    let kinds = [
        (NodeKind::Fight, Help::LegendFight),
        (NodeKind::Boss, Help::LegendBoss),
        (NodeKind::Chest, Help::LegendChest),
        (NodeKind::Event, Help::LegendEvent),
        (NodeKind::Rest, Help::LegendRest),
        (NodeKind::Reminder, Help::LegendReminder),
    ];
    let say = |h: Help| f.session.say(h);
    let compact = f.layout.compact();
    let mut panel = c.spawn(crate::look::panel::padded(crate::layout::map::legend(
        f.layout,
    )));
    panel.insert(Legend);
    if compact {
        panel.entry::<Node>().and_modify(|mut n| {
            n.flex_direction = FlexDirection::Row;
            n.flex_wrap = FlexWrap::Wrap;
            n.column_gap = px(18.0);
            n.row_gap = px(0.0);
            n.padding = UiRect::axes(px(10.0), px(2.0));
        });
    }
    panel.with_children(|c| {
        if !compact {
            c.spawn(text(say(Help::Legend), theme::BODY, theme::GLOW));
        }
        for (kind, name) in kinds {
            key(c, fill(kind), (icons, Icon::for_node(kind)), say(name));
        }
    });
}

/// A row of the legend: a small node, then its name.
fn key(c: &mut ChildSpawnerCommands, fill: Color, (icons, icon): (&Icons, Icon), name: String) {
    c.spawn((
        Node {
            align_items: AlignItems::Center,
            column_gap: px(12.0),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        let mut dot = c.spawn((
            Node {
                width: px(30.0),
                height: px(30.0),
                border: px(3.0).all(),
                border_radius: BorderRadius::all(px(15.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(fill),
            BorderColor::all(theme::PANEL_EDGE),
            Pickable::IGNORE,
        ));
        dot.with_child(icons.node(icon, 20.0, theme::TEXT));
        c.spawn(text(name, theme::BODY_S, theme::TEXT));
    });
}
