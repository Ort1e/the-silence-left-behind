//! The card under the pointer (or under a finger that stays), with its text at full size.

use super::Preview;
use crate::Playing;
use crate::input::{Hover, PointerAt};
use crate::layout::Layout;
use crate::look::card;
use crate::look::icons::Icons;
use crate::look::theme::{self, text};
use crate::state::Fight;
use crate::target::Target;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use presenter::Rarity;
use presenter::view;

/// What the panel was last filled with, and which panel.
#[derive(Default)]
pub(super) struct Filled {
    panel: Option<Entity>,
    card: Option<CardText>,
}

/// The fight and what of it is pointed at.
#[derive(SystemParam)]
pub(super) struct Pointed<'w> {
    fight: Res<'w, Playing>,
    hover: Res<'w, Hover>,
    pointer: Res<'w, PointerAt>,
}

pub(super) fn preview(
    pointed: Pointed,
    icons: Res<Icons>,
    mut commands: Commands,
    mut panel: Query<(Entity, &mut Visibility, &mut Node), With<Preview>>,
    mut shown: Local<Filled>,
) {
    let Ok((e, mut visible, mut node)) = panel.single_mut() else {
        return;
    };
    let Pointed {
        fight,
        hover,
        pointer,
    } = pointed;
    let wanted = hover.0.and_then(|t| preview_text(&fight, t));
    if shown.panel == Some(e) && shown.card == wanted {
        return;
    }
    visible.set_if_neq(match wanted {
        Some(_) => Visibility::Inherited,
        None => Visibility::Hidden,
    });
    let layout = fight.layout;
    if layout.compact() {
        // Away from the finger.
        let on_left = pointer.0.is_some_and(|p| p.x < layout.screen().x / 2.0);
        node.left = px(layout.preview(on_left).min.x);
    }
    if let Some(told) = &wanted {
        let icon = hover
            .0
            .and_then(|t| fight.card_at(t))
            .and_then(|c| fight.session.bout.table().map(|g| g.icon(c)))
            // A phone keeps the room for the text.
            .filter(|_| layout == Layout::Wide);
        commands
            .entity(e)
            .despawn_related::<Children>()
            .with_children(|c| {
                let CardText {
                    name,
                    kind,
                    body,
                    flavor,
                    rarity,
                } = told;
                let color = theme::rarity_color(*rarity);
                c.spawn(text(name.clone(), theme::TITLE, color));
                card::rarity_line(c, &fight, *rarity);
                c.spawn(text(kind.clone(), theme::NOTE, theme::MUTED));
                if let Some(i) = icon {
                    c.spawn(icons.node(i, 72.0, theme::MUTED));
                }
                c.spawn(text(body.clone(), theme::BODY, theme::TEXT));
                if let Some(flavor) = flavor {
                    c.spawn(text(flavor.clone(), theme::BODY, theme::MUTED));
                }
            });
    }
    *shown = Filled {
        panel: Some(e),
        card: wanted,
    };
}

/// What is told about the card under the pointer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardText {
    pub name: String,
    /// Type line.
    pub kind: String,
    pub body: String,
    pub flavor: Option<String>,
    pub rarity: Option<Rarity>,
}

pub fn preview_text(f: &Fight, t: Target) -> Option<CardText> {
    if matches!(t, Target::Relic(_) | Target::Relics) {
        return super::relics::preview_text(f, t);
    }
    let g = f.session.bout.table()?;
    if let Some(c) = f.card_at(t) {
        // A card on the enemy's side reads as it plays it (a class card in its pools too), with no rarity.
        let theirs = matches!(
            t,
            Target::Field(presenter::Who::Enemy, _) | Target::Played(presenter::Who::Enemy, _)
        );
        let known = g.known_card(f.session.voice(), c, theirs);
        return Some(CardText {
            name: known.name,
            kind: known.kind,
            body: known.body,
            flavor: f.session.flavor(c),
            rarity: known.rarity,
        });
    }
    // A face-down enemy card: only its hint.
    let v = &f.playback.stage().card(t)?.view;
    Some(CardText {
        name: card::name(v, f.session.voice()),
        kind: String::new(),
        body: v
            .hint
            .as_ref()
            .map_or(String::new(), |h| view::hint_words(f.session.voice(), h)),
        flavor: None,
        rarity: None,
    })
}
