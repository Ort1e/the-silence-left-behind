//! The big card: a card at full size (its frame, its picture, its name and numbers) with its text
//! beside or under it. Every place that reads a card in full uses it (`Go::Over(OverGo::Look)`, `Go::Run(RunGo::PickCard)`).

use crate::layout::sizes;
use crate::look::icons::Icons;
use crate::look::shrink::Shrink;
use crate::look::theme::{self, text};
use crate::look::{card, card_face, terms};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Voice;
use presenter::view::CardView;

/// The card's size, 3:4 as the artwork: it tops the detail box.
pub fn size() -> Vec2 {
    let inner = crate::layout::detail_box::area().size() - 2.0 * (theme::EDGE + sizes::SPACE_M);
    let w = inner.x.min(330.0);
    Vec2::new(w, (w * 4.0 / 3.0).round())
}

/// The node holding the card and its text, in a column. In a scrolled box (`in_a_scroller`), the
/// content keeps its natural height and overflows: the box scrolls it, and the words keep their
/// room instead of shrinking their texts to fit.
pub fn holder(in_a_scroller: bool) -> impl Bundle + use<> {
    let mut node = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        column_gap: px(sizes::SPACE_M),
        row_gap: px(sizes::SPACE_M),
        overflow: Overflow::clip(),
        // `clip` keeps its content's height as its least: the box's height wins.
        min_height: px(0.0),
        ..default()
    };
    if in_a_scroller {
        node.flex_shrink = 0.0;
    }
    (node, Pickable::IGNORE)
}

/// The card itself, at `size()`.
pub fn spawn(c: &mut ChildSpawnerCommands, icons: &Icons, voice: Voice, v: &CardView) {
    sized(c, icons, voice, v, size());
}

/// The card itself, at another size.
pub fn sized(c: &mut ChildSpawnerCommands, icons: &Icons, voice: Voice, v: &CardView, size: Vec2) {
    c.spawn(card::flowing(size))
        .with_children(|c| card_face::face(c, icons, voice, v, size));
}

/// The node for the card's text: it fills what the card leaves.
pub fn words() -> impl Bundle + use<> {
    (
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(sizes::SPACE_S),
            flex_grow: 1.0,
            flex_basis: px(0.0),
            min_width: px(0.0),
            // The words take the height left, and shrink if they are longer.
            align_self: AlignSelf::Stretch,
            min_height: px(0.0),
            ..default()
        },
        Shrink,
        Pickable::IGNORE,
    )
}

/// What is not printed on the card.
pub struct Said<'a> {
    pub kind: &'a str,
    /// A monster's ATK and DEF, when something changes them.
    pub stats: Option<&'a str>,
    pub body: &'a str,
    /// What acts on a monster of the field, under its title.
    pub effects: Option<(String, &'a [String])>,
    pub flavor: Option<&'a str>,
    /// The text is read as the enemy plays the card.
    pub enemy: bool,
    /// The words are defined under the text: a controller can't point at them.
    pub listed: bool,
}

/// Spawns what is said beside or under a card.
pub fn said(c: &mut ChildSpawnerCommands, voice: Voice, s: Said) {
    c.spawn(text(s.kind, theme::NOTE, theme::MUTED));
    if let Some(stats) = s.stats {
        c.spawn(text(stats, theme::BODY_S, theme::TEXT));
    }
    terms::rules(c, voice, s.body, s.enemy, (theme::BODY_S, theme::TEXT));
    if let Some((title, lines)) = s.effects {
        c.spawn(text(title, theme::BODY_S, theme::GLOW));
        for line in lines {
            c.spawn(text(line.as_str(), theme::NOTE, theme::TEXT));
        }
    }
    if s.listed {
        terms::listed(c, voice, &[s.body], s.enemy);
    }
    if let Some(flavor) = s.flavor {
        c.spawn(text(flavor, theme::NOTE, theme::MUTED));
    }
}
