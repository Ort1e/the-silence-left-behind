//! An ending: the scene stays, and what was won, or the curse, stands in the spotlight as its card or its icon.

use super::choice;
use crate::layout::event as layout;
use crate::layout::sizes;
use crate::look::icons::Icons;
use crate::look::theme::{self, centered};
use crate::look::{card, card_face, shrink::Shrink};
use crate::place;
use crate::state::Fight;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::{self, EffectRow};

pub(super) fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, gains: &[EffectRow]) {
    let node = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: px(sizes::SPACE_L),
        overflow: Overflow::clip(),
        ..place(layout::result())
    };
    c.spawn((node, Shrink, Pickable::IGNORE))
        .with_children(|c| {
            // A card over an icon; a curse over another card.
            let prize = gains
                .iter()
                .filter(|g| g.card.is_some())
                .min_by_key(|g| g.role);
            match prize.and_then(|g| g.card.as_ref()) {
                Some(named) => {
                    let size = layout::prize();
                    let seen = view::card_view(&f.session, named.id);
                    c.spawn(card::flowing(size)).with_children(|c| {
                        card_face::face(c, icons, f.session.voice(), &seen, size);
                    });
                }
                None => {
                    if let Some(first) = gains.first() {
                        let side = 150.0;
                        c.spawn(icons.node(first.icon, side, choice::color(first.role)));
                    }
                }
            }
            for row in gains {
                let size = theme::TITLE;
                c.spawn(centered(row.text.clone(), size, choice::color(row.role)));
            }
        });
}
