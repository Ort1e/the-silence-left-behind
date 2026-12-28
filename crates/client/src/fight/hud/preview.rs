//! The card under the pointer (or under a finger that stays), with its text at full size.

use super::Preview;
use crate::Playing;
use crate::input::{Hover, PointerAt};
use crate::layout::Layout;
use crate::look::card;
use crate::look::icons::Icons;
use crate::look::terms;
use crate::look::theme::{self, text};
use crate::state::Fight;
use crate::target::Target;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use presenter::Rarity;
use presenter::Zone;
use presenter::text::CardWord;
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
    let at = fight.picking.pinned().or(hover.0);
    let wanted = at.and_then(|t| preview_text(&fight, t));
    if shown.panel == Some(e) && shown.card == wanted {
        return;
    }
    visible.set_if_neq(match wanted {
        Some(_) => Visibility::Inherited,
        None => Visibility::Hidden,
    });
    let layout = fight.layout;
    // A pinned panel stays put, or its words would flee the finger.
    if layout.compact() && fight.picking.pinned().is_none() {
        // Away from the finger.
        let on_left = pointer.0.is_some_and(|p| p.x < layout.screen().x / 2.0);
        node.left = px(layout.preview(on_left).min.x);
    }
    if let Some(told) = &wanted {
        let icon = at
            .and_then(|t| fight.card_at(t))
            .and_then(|c| fight.session.bout.table().map(|g| g.icon(c)))
            // A phone keeps the room for the text, and so do the effects on a monster.
            .filter(|_| layout == Layout::Wide && told.effects.is_empty());
        commands
            .entity(e)
            .despawn_related::<Children>()
            .with_children(|c| {
                let CardText {
                    name,
                    kind,
                    stats,
                    body,
                    effects,
                    flavor,
                    rarity,
                    enemy,
                } = told;
                let color = theme::rarity_color(*rarity);
                c.spawn(text(name.clone(), theme::TITLE, color));
                card::rarity_line(c, &fight, *rarity);
                c.spawn(text(kind.clone(), theme::NOTE, theme::MUTED));
                if let Some(stats) = stats {
                    c.spawn(text(stats.clone(), theme::BODY, theme::TEXT));
                }
                if let Some(i) = icon {
                    c.spawn(icons.node(i, 72.0, theme::MUTED));
                }
                let voice = fight.session.voice();
                terms::rules(c, voice, body, *enemy, (theme::BODY, theme::TEXT));
                if !effects.is_empty() {
                    let title = fight.session.say(CardWord::Effects);
                    c.spawn(text(title, theme::BODY, theme::GLOW));
                    for line in effects {
                        c.spawn(text(line.clone(), theme::NOTE, theme::TEXT));
                    }
                }
                if fight.controller && fight.picking.pinned().is_some() {
                    terms::listed(c, voice, &[body], *enemy);
                }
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
    /// A monster's ATK and DEF.
    pub stats: Option<String>,
    pub body: String,
    /// What acts on a monster of the field, one line each.
    pub effects: Vec<String>,
    pub flavor: Option<String>,
    pub rarity: Option<Rarity>,
    /// The text is read as the enemy plays the card.
    pub enemy: bool,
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
        let at = match t {
            Target::Field(who, Zone::Monster(z)) => Some((who, z)),
            _ => None,
        };
        let voice = f.session.voice();
        let effects = at.map_or_else(Vec::new, |(w, z)| g.effect_lines(voice, w, z));
        return Some(CardText {
            name: known.name,
            kind: known.kind,
            stats: g.stats_line(voice, c, at),
            body: known.body,
            // What acts on it takes the flavor's room.
            flavor: f.session.flavor(c).filter(|_| effects.is_empty()),
            effects,
            rarity: known.rarity,
            enemy: theirs,
        });
    }
    // A face-down enemy card: only its hint.
    let v = &f.playback.stage().card(t)?.view;
    Some(CardText {
        name: card::name(v, f.session.voice()),
        kind: String::new(),
        stats: None,
        effects: Vec::new(),
        body: v
            .hint
            .as_ref()
            .map_or(String::new(), |h| view::hint_words(f.session.voice(), h)),
        flavor: None,
        rarity: None,
        enemy: false,
    })
}
