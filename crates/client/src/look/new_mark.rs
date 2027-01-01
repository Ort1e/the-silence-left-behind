//! What was found and not looked at yet: a dot on the button that leads to it, a word on the thing itself.

use super::theme::{self, text};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

const DOT: f32 = 14.0;
/// How far it stands out of the button: the words of a narrow tab stay clear.
const OUT: f32 = 6.0;

/// On the corner of a button.
pub fn dot(c: &mut ChildSpawnerCommands) {
    c.spawn(mark(Node {
        position_type: PositionType::Absolute,
        top: px(-OUT),
        right: px(-OUT),
        ..default()
    }));
}

/// At the end of a line that a scrolling list would clip a corner of.
pub fn in_line(c: &mut ChildSpawnerCommands) {
    c.spawn(mark(Node {
        flex_shrink: 0.0,
        ..default()
    }));
}

fn mark(at: Node) -> impl Bundle {
    (
        Node {
            width: px(DOT),
            height: px(DOT),
            border: px(2.0).all(),
            border_radius: BorderRadius::MAX,
            ..at
        },
        BackgroundColor(theme::GLOW),
        BorderColor::all(theme::BACKGROUND),
        Pickable::IGNORE,
    )
}

/// On a card, over its picture.
pub fn on_card(c: &mut ChildSpawnerCommands, word: String) {
    let node = Node {
        position_type: PositionType::Absolute,
        top: percent(22.0),
        left: percent(5.0),
        padding: UiRect::axes(px(8.0), px(1.0)),
        border_radius: BorderRadius::all(px(theme::RADIUS_BOX)),
        ..default()
    };
    c.spawn((node, BackgroundColor(theme::GLOW), Pickable::IGNORE))
        .with_child(text(word, theme::NOTE, theme::BACKGROUND));
}
