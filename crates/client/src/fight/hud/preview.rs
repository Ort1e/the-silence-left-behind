//! The card under the pointer with its text at full size.

use super::{Preview, PreviewBar};
use crate::Playing;
use crate::input::{Hover, PointerAt};
use crate::layout;
use crate::look::card;
use crate::look::card_big;
use crate::look::icons::Icons;
use crate::look::terms;
use crate::look::theme::{self, text};
use crate::state::Fight;
use crate::target::Target;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use presenter::text::CardWord;
use presenter::view::{self, CardView};
use presenter::{CardId, Zone};

/// The card drawn at the top of the panel: which one.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PanelCard(pub Option<CardId>);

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
}

/// Gives the panel to a card that starts at work, until the player points elsewhere.
pub(super) fn take(mut fight: ResMut<Playing>, hover: Res<Hover>, pointer: Res<PointerAt>) {
    let now = at_work(&fight).map(|t| (t, fight.card_at(t)));
    let onto = hover.0.filter(|&t| preview_text(&fight, t).is_some());
    let frozen = fight.frozen();
    // Only the panel reads it, as in `keep`.
    let picking = &mut fight.bypass_change_detection().picking;
    picking.work(now, onto, pointer.0);
    if frozen {
        picking.release();
    }
}

/// Remembers the card the pointer comes on, so that its panel stays when it leaves.
pub(super) fn keep(mut fight: ResMut<Playing>, hover: Res<Hover>) {
    let Some(t) = hover.0.filter(|_| hover.is_changed()) else {
        return;
    };
    if preview_text(&fight, t).is_some() {
        let card = fight.card_at(t);
        // Only the panel reads it: nothing else of the fight changed.
        fight.bypass_change_detection().picking.keep(t, card);
    }
}

/// The kept card, if its panel may still show: the card is where it was, and nothing is over the fight.
fn kept(f: &Fight) -> Option<Target> {
    let (t, card) = f.picking.kept()?;
    if f.frozen() || f.card_at(t) != card {
        return None;
    }
    Some(t)
}

/// The card pinned, else the one pointed at.
pub(crate) fn pointing(f: &Fight, hover: Option<Target>) -> Option<Target> {
    let told = |t: &Target| preview_text(f, *t).is_some();
    f.picking.pinned().or(hover.filter(told))
}

/// The card at work, read in the panel.
pub(crate) fn at_work(f: &Fight) -> Option<Target> {
    if f.frozen() {
        return None;
    }
    let (who, i) = f.playback.stage().at_work()?;
    let t = Target::Played(who, i);
    f.card_at(t).map(|_| t)
}

/// The panel's content: a card, then what is not printed on it; else (a relic, a face-down card) text only.
fn fill(c: &mut ChildSpawnerCommands, fight: &Fight, icons: &Icons, told: &CardText) {
    let voice = fight.session.voice();
    let listed = fight.controller && fight.picking.pinned().is_some();
    let CardText {
        face,
        name,
        kind,
        stats,
        body,
        effects,
        flavor,
        enemy,
    } = told;
    let Some(face) = face else {
        c.spawn(text(name.clone(), theme::TITLE, theme::TEXT));
        c.spawn(text(kind.clone(), theme::NOTE, theme::MUTED));
        terms::rules(c, voice, body, *enemy, (theme::BODY_S, theme::TEXT));
        if listed {
            terms::listed(c, voice, &[body], *enemy);
        }
        return;
    };
    let size = layout::preview_card().size();
    let row = Node {
        justify_content: JustifyContent::Center,
        flex_shrink: 0.0,
        ..default()
    };
    c.spawn((PanelCard(face.card), row, Pickable::IGNORE))
        .with_children(|c| card_big::sized(c, icons, voice, face, size));
    let title = fight.session.say(CardWord::Effects);
    let said = card_big::Said {
        kind,
        // The card shows the numbers: the line is there to tell what they were before.
        stats: stats.as_deref().filter(|_| !effects.is_empty()),
        body,
        effects: (!effects.is_empty()).then_some((title, effects.as_slice())),
        flavor: flavor.as_deref(),
        enemy: *enemy,
        listed,
    };
    card_big::said(c, voice, said);
}

/// Shows the scroll bar of a text longer than its panel, beside the panel.
pub(super) fn bar(
    panel: Query<(&Visibility, &ComputedNode), With<Preview>>,
    mut bar: Query<&mut Visibility, (With<PreviewBar>, Without<Preview>)>,
) {
    let (Ok((seen, computed)), Ok(mut visible)) = (panel.single(), bar.single_mut()) else {
        return;
    };
    let long = computed.content_size().y > computed.size().y + 1.0;
    visible.set_if_neq(match *seen != Visibility::Hidden && long {
        true => Visibility::Inherited,
        false => Visibility::Hidden,
    });
}

pub(super) fn preview(
    pointed: Pointed,
    icons: Res<Icons>,
    mut commands: Commands,
    mut panel: Query<(Entity, &mut Visibility), With<Preview>>,
    mut shown: Local<Filled>,
) {
    let Ok((e, mut visible)) = panel.single_mut() else {
        return;
    };
    let Pointed { fight, hover } = pointed;
    let told = |t: &Target| preview_text(&fight, *t).is_some();
    let pointed = pointing(&fight, hover.0);
    let working = at_work(&fight);
    let wanted = if fight.picking.taken() {
        // Once its work is done, the card stays as it was read.
        let now = working.and_then(|t| preview_text(&fight, t));
        now.or_else(|| shown.card.clone())
    } else {
        let at = pointed.or(working).or_else(|| kept(&fight).filter(told));
        at.and_then(|t| preview_text(&fight, t))
    };
    if shown.panel == Some(e) && shown.card == wanted {
        return;
    }
    visible.set_if_neq(match wanted {
        Some(_) => Visibility::Inherited,
        None => Visibility::Hidden,
    });
    if let Some(told) = &wanted {
        commands
            .entity(e)
            .despawn_related::<Children>()
            // Another card is read from its top.
            .insert(ScrollPosition::default())
            .with_children(|c| fill(c, &fight, &icons, told));
    }
    *shown = Filled {
        panel: Some(e),
        card: wanted,
    };
}

/// What is told about the card under the pointer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardText {
    /// The card drawn above its words; `None` for what has none (a relic, a face-down card).
    pub face: Option<CardView>,
    pub name: String,
    /// Type line.
    pub kind: String,
    /// A monster's ATK and DEF.
    pub stats: Option<String>,
    pub body: String,
    /// What acts on a monster of the field, one line each.
    pub effects: Vec<String>,
    pub flavor: Option<String>,
    /// The text is read as the enemy plays the card.
    pub enemy: bool,
}

pub fn preview_text(f: &Fight, t: Target) -> Option<CardText> {
    if matches!(t, Target::Relic(_)) {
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
        let face = f.playback.stage().card(t).map(|x| x.view.clone());
        return Some(CardText {
            face: face
                .filter(|v| !v.face_down && v.card == Some(c))
                .or_else(|| Some(g.card_view(c))),
            name: known.name,
            kind: known.kind,
            stats: g.stats_line(voice, c, at),
            body: known.body,
            // What acts on it takes the flavor's room.
            flavor: f.session.flavor(c).filter(|_| effects.is_empty()),
            effects,
            enemy: theirs,
        });
    }
    // A face-down enemy card: only its hint.
    let v = &f.playback.stage().card(t)?.view;
    Some(CardText {
        face: None,
        name: card::name(v, f.session.voice()),
        kind: String::new(),
        stats: None,
        effects: Vec::new(),
        body: v
            .hint
            .as_ref()
            .map_or(String::new(), |h| view::hint_words(f.session.voice(), h)),
        flavor: None,
        enemy: false,
    })
}
