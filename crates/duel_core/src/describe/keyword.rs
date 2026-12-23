//! The words a card text uses without explaining them, and what they mean.

use crate::card::{Action, CardDef, Cost, CounterSource, Effect, Trigger};
use crate::content::RelicEffect;
use crate::lang::Language;
use crate::lang::phrases::KeywordPhrase;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyword {
    Erode,
    TagOut,
    Emerge,
    Quick,
    EnemyQuick,
    Piercing,
    Herald,
    Vestiges,
    Pool,
}

impl Keyword {
    pub const ALL: [Keyword; 9] = [
        Keyword::Erode,
        Keyword::TagOut,
        Keyword::Emerge,
        Keyword::Quick,
        Keyword::EnemyQuick,
        Keyword::Piercing,
        Keyword::Herald,
        Keyword::Vestiges,
        Keyword::Pool,
    ];
}

/// The keywords of a card, each once, in the enemy's hands (`enemy`, usually `d.enemy`) or the player's. A draft
/// has a written text: none.
pub fn keywords(d: &CardDef, enemy: bool) -> Vec<Keyword> {
    if d.draft {
        return Vec::new();
    }
    let mut found: Vec<Keyword> = Vec::new();
    if d.herald {
        found.push(Keyword::Herald);
    }
    if d.burrow.is_some() {
        found.push(Keyword::Emerge);
    }
    for e in &d.effects {
        of_effect(e, &mut found, enemy);
    }
    Keyword::ALL
        .into_iter()
        .filter(|k| found.contains(k))
        .collect()
}

pub fn relic_keywords(e: &RelicEffect) -> Vec<Keyword> {
    match e {
        RelicEffect::LowerMillCost { .. } => vec![Keyword::Erode],
        _ => Vec::new(),
    }
}

fn of_effect(e: &Effect, found: &mut Vec<Keyword>, enemy: bool) {
    if matches!(e.cost, Some(Cost::Mill { .. })) {
        found.push(Keyword::Erode);
    }
    match e.trigger {
        Trigger::TagIn => found.push(Keyword::TagOut),
        Trigger::OnEmerge => found.push(Keyword::Emerge),
        Trigger::Quick if enemy => found.push(Keyword::EnemyQuick),
        Trigger::Quick => found.push(Keyword::Quick),
        _ => {}
    }
    of_action(&e.action, found, enemy);
}

fn of_action(a: &Action, found: &mut Vec<Keyword>, enemy: bool) {
    match a {
        Action::OneOf(list) | Action::OpponentChooses(list) => {
            list.iter().for_each(|a| of_action(a, found, enemy));
        }
        Action::EvadeAndTagOut => found.push(Keyword::TagOut),
        Action::CounterBoost { on, .. } => match on {
            CounterSource::TagOut => found.push(Keyword::TagOut),
            CounterSource::Emerge => found.push(Keyword::Emerge),
            CounterSource::OwnTurnStart
            | CounterSource::OwnSummon
            | CounterSource::Returned
            | CounterSource::Banished
            | CounterSource::Milled => {}
        },
        Action::Unearth(_) => found.push(Keyword::Emerge),
        Action::Piercing => found.push(Keyword::Piercing),
        Action::AmalgamSummon => found.extend([Keyword::Vestiges, Keyword::Pool]),
        Action::AmalgamFromGraveyard => found.push(Keyword::Vestiges),
        Action::MillSelf(_) => found.push(Keyword::Pool),
        Action::Accord => found.push(Keyword::Vestiges),
        Action::SummonFromPool(_) | Action::NextPoolEarly => found.push(Keyword::Pool),
        // The enemy banishes from its pool, you from your deck.
        Action::BanishFromDeck(_) if enemy => found.push(Keyword::Pool),
        _ => {}
    }
}

/// "(Erode N: send the top N cards of your deck to the graveyard.)"
pub fn keyword_text(l: &Language, k: Keyword) -> String {
    l.say(match k {
        Keyword::Erode => KeywordPhrase::Erode,
        Keyword::TagOut => KeywordPhrase::TagOut,
        Keyword::Emerge => KeywordPhrase::Emerge,
        Keyword::Quick => KeywordPhrase::Quick,
        Keyword::EnemyQuick => KeywordPhrase::EnemyQuick,
        Keyword::Piercing => KeywordPhrase::Piercing,
        Keyword::Herald => KeywordPhrase::Herald,
        Keyword::Vestiges => KeywordPhrase::Vestiges,
        Keyword::Pool => KeywordPhrase::Pool,
    })
}
