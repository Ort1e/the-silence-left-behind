//! One card: a dark tile in its hand-drawn frame (one per family), a big icon, its numbers.

use crate::look::frames;
use crate::look::theme::{self, text};
use crate::place;
use crate::state::Fight;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Icon;
use presenter::Rarity;
use presenter::Voice;
use presenter::text::CardWord;
use presenter::view::CardView;
use std::f32::consts::FRAC_PI_2;

pub fn frame(r: Rect) -> impl Bundle + use<> {
    tile(r.size(), place(r))
}

/// A card in the flow of its parent (a list, a column), `size` wide and high, never shrunk.
pub fn flowing(size: Vec2) -> impl Bundle + use<> {
    let node = Node {
        width: px(size.x),
        height: px(size.y),
        flex_shrink: 0.0,
        ..default()
    };
    tile(size, node)
}

/// The root of a drawn card: its face clips what doesn't fit (the preview has the whole text).
#[derive(Component)]
pub struct CardTile;

fn tile(size: Vec2, base: Node) -> impl Bundle + use<> {
    (
        CardTile,
        Node {
            border_radius: BorderRadius::all(px(9.0)),
            padding: if frames::has_art(size) {
                UiRect::ZERO
            } else {
                UiRect::all(px(frames::SLICE * 0.5 + 3.0))
            },
            flex_direction: FlexDirection::Column,
            // Visible: the state mark sits outside the card; the face's own parts clip their text.
            ..base
        },
        BackgroundColor(theme::CARD),
        shadow(None),
        Pickable::default(),
    )
}

pub fn shadow(glow: Option<Color>) -> BoxShadow {
    match glow {
        Some(c) => BoxShadow::new(c.with_alpha(0.55), px(0.0), px(0.0), px(2.0), px(12.0)),
        None => BoxShadow::new(
            Color::BLACK.with_alpha(0.5),
            px(0.0),
            px(4.0),
            px(0.0),
            px(8.0),
        ),
    }
}

/// The glow of a card the game waits for; `t`: from 0 (small) to 1.
pub fn beat(c: Color, t: f32) -> BoxShadow {
    let (spread, blur) = (2.0 + 5.0 * t, 12.0 + 10.0 * t);
    let c = c.with_alpha(0.55 + 0.35 * t);
    BoxShadow::new(c, px(0.0), px(0.0), px(spread), px(blur))
}

/// How a card on the field is turned: a monster in defense lies on its side.
pub fn turn(v: &CardView) -> f32 {
    if v.attack_position { 0.0 } else { -FRAC_PI_2 }
}

/// The name shown: a hidden card has none of its own.
pub fn name(v: &CardView, voice: Voice) -> String {
    match v.card {
        Some(c) if v.copies > 1 => voice.say(CardWord::Copies {
            n: v.copies,
            name: voice.card(c),
        }),
        Some(c) => voice.card(c),
        None => voice.say(CardWord::FaceDown),
    }
}

/// What a card says besides its name and numbers, one line each.
pub fn status(v: &CardView, voice: Voice) -> Vec<String> {
    let say = |w: CardWord| voice.say(w);
    let mut out = Vec::new();
    if v.face_down {
        out.extend(v.card.is_some().then(|| say(CardWord::Set)));
        out.extend(
            v.hint
                .as_ref()
                .map(|h| presenter::view::hint_words(voice, h)),
        );
    }
    if !v.attack_position {
        out.push(say(CardWord::Defending));
    }
    if v.counters > 0 {
        out.push(say(CardWord::Counters { n: v.counters }));
    }
    if v.materials > 0 {
        out.push(say(CardWord::Materials { n: v.materials }));
    }
    if v.negated {
        out.push(say(CardWord::Negated));
    }
    if v.cannot_attack {
        out.push(say(CardWord::CannotAttack));
    }
    out
}

/// What a monster's own picture doesn't show: it is face-down, or negated. Each by a shape and a word.
pub fn marks(v: &CardView, voice: Voice) -> Vec<(Icon, String)> {
    let set = v.face_down && v.card.is_some() && v.atk.is_some();
    let set = set.then(|| (Icon::TwoShadows, voice.say(CardWord::Set)));
    let negated = v
        .negated
        .then(|| (Icon::Interdiction, voice.say(CardWord::Negated)));
    set.into_iter().chain(negated).collect()
}

/// The rarity, readable without its color: 1, 2 or 3 small diamonds, a big one for Unique.
pub fn pips(c: &mut ChildSpawnerCommands, r: Rarity) {
    let (n, side) = match r {
        Rarity::Common => (1, 6.0),
        Rarity::Uncommon => (2, 6.0),
        Rarity::Rare => (3, 6.0),
        Rarity::Unique => (1, 11.0),
    };
    for _ in 0..n {
        c.spawn((
            Pip,
            Node {
                width: px(side),
                height: px(side),
                margin: UiRect::horizontal(px(1.5)),
                ..default()
            },
            UiTransform::from_rotation(Rot2::degrees(45.0)),
            BackgroundColor(theme::rarity_color(Some(r))),
            Pickable::IGNORE,
        ));
    }
}

/// The pips alone, in a row of their own.
pub fn pip_row(c: &mut ChildSpawnerCommands, r: Rarity) {
    let row = Node {
        align_items: AlignItems::Center,
        column_gap: px(4.0),
        ..default()
    };
    c.spawn((row, Pickable::IGNORE))
        .with_children(|c| pips(c, r));
}

/// The word and the pips, under the name in a detail text.
pub fn rarity_line(c: &mut ChildSpawnerCommands, f: &Fight, r: Option<Rarity>) {
    let Some(r) = r else { return };
    rarity_word(c, &f.session.say(CardWord::rarity(r)), r);
}

/// `rarity_line` with the word already said.
pub fn rarity_word(c: &mut ChildSpawnerCommands, word: &str, r: Rarity) {
    c.spawn((
        Node {
            align_items: AlignItems::Center,
            column_gap: px(4.0),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        pips(c, r);
        c.spawn(text(
            word.to_owned(),
            theme::NOTE,
            theme::rarity_color(Some(r)),
        ));
    });
}

/// One diamond of a rarity.
#[derive(Component)]
pub struct Pip;
