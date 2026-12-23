//! An effect as a sentence: what triggers it, its cost, what it does, how often.

use super::{action, capitalize, cost};
use crate::card::{Action, Effect, Trigger};
use crate::lang::Language;
use crate::lang::phrases::{Mood, SentencePhrase, TriggerPhrase};

/// One effect as a sentence, e.g. "On summon: you can draw 1. Once per turn."
pub fn effect_text(l: &Language, e: &Effect) -> String {
    sentence(l, e, e.mandatory, false)
}

/// `always`: its controller has no choice ("must", and every enemy card), so no "you can". `enemy`: in the enemy's
/// hands (no deck: its pool).
pub(super) fn sentence(l: &Language, e: &Effect, always: bool, enemy: bool) -> String {
    let plain = !lasts(&e.action) && e.if_life_at_most.is_none();
    let choice = !always && e.trigger == Trigger::OnSummon && plain;
    let mood = if choice { Mood::Can } else { Mood::Do };
    let mut effect = action::text_as(l, &e.action, mood, enemy);
    if matches!(e.action, Action::SelfAtk(_)) && e.trigger != Trigger::Continuous {
        effect = l.say(SentencePhrase::ThisTurn { effect });
    }
    if let Some(n) = e.if_life_at_most {
        effect = l.say(SentencePhrase::IfLifeAtMost { n, effect });
    }
    if let Some(c) = &e.cost {
        let cost = cost::text(l, c, mood);
        effect = l.say(SentencePhrase::Cost { cost, effect });
    }
    let text = match trigger(e, choice) {
        Some(phrase) => l.say(phrase(effect)),
        None => effect,
    };
    let mut text = capitalize(&l.say(SentencePhrase::End { text }));
    if e.once_per_turn {
        text = l.say(match e.action {
            Action::BlockAttack | Action::ProtectAllies(_) => {
                SentencePhrase::OncePerTurnSaid { text }
            }
            _ => SentencePhrase::OncePerTurn { text },
        });
    }
    if e.once_per_fight {
        text = l.say(SentencePhrase::OncePerFight { text });
    }
    text
}

/// A trap trigger that reads once for all its effects ("When the opponent attacks: negate it; destroy the monster").
fn is_trap_trigger(t: Trigger) -> bool {
    matches!(
        t,
        Trigger::WhenEnemyAttacks
            | Trigger::WhenEnemyMonsterEffect
            | Trigger::WhenEnemySpell
            | Trigger::WhenOwnMonsterDestroyed
            | Trigger::WhenOpponentSpecialSummons
            | Trigger::WhenOwnMonsterDestroysByBattle
    )
}

/// Whether `b` joins `a` in one sentence: the same trap trigger, nothing else said (no cost, no limit).
pub(super) fn joins(a: &Effect, b: &Effect) -> bool {
    let plain = |e: &Effect| {
        e.cost.is_none()
            && !e.once_per_turn
            && !e.once_per_fight
            && e.if_life_at_most.is_none()
            && !matches!(e.action, Action::EvadeAndTagOut)
    };
    a.trigger == b.trigger && is_trap_trigger(a.trigger) && plain(a) && plain(b)
}

/// Effects that `joins` as one sentence: "When the opponent attacks: negate the attack; destroy the attacking monster."
pub(super) fn joined(l: &Language, group: &[&Effect], enemy: bool) -> String {
    let mut parts = group
        .iter()
        .map(|e| action::text_as(l, &e.action, Mood::Do, enemy));
    let first = parts.next().unwrap_or_default();
    let effect = parts.fold(first, |first, second| {
        l.say(SentencePhrase::Then { first, second })
    });
    let text = match trigger(group[0], false) {
        Some(phrase) => l.say(phrase(effect)),
        None => effect,
    };
    capitalize(&l.say(SentencePhrase::End { text }))
}

/// Turned on by the summon, but it reads as a lasting effect.
fn lasts(a: &Action) -> bool {
    matches!(a, Action::BurnOnBattleDestroy(_))
}

/// What is said before an effect.
fn trigger(e: &Effect, choice: bool) -> Option<fn(String) -> TriggerPhrase> {
    use TriggerPhrase as P;
    Some(match (&e.trigger, &e.action) {
        (Trigger::WhenEnemyAttacks, Action::EvadeAndTagOut) => |effect| P::Evade { effect },
        (Trigger::WhenEnemyAttacks, _) => |effect| P::WhenEnemyAttacks { effect },
        (Trigger::WhenEnemyMonsterEffect, _) => |effect| P::WhenEnemyMonsterEffect { effect },
        (Trigger::WhenEnemySpell, _) => |effect| P::WhenEnemySpell { effect },
        (Trigger::OnSummon, a) if lasts(a) => return None,
        (Trigger::OnSummon, _) if choice => |effect| P::OnSummonCan { effect },
        (Trigger::OnSummon, _) => |effect| P::OnSummon { effect },
        (Trigger::OnEmerge, _) => |effect| P::OnEmerge { effect },
        (Trigger::OnAllySummoned, _) => |effect| P::OnAllySummoned { effect },
        (Trigger::OnAllyDestroyed, _) => |effect| P::OnAllyDestroyed { effect },
        (Trigger::OnBanished, _) => |effect| P::OnBanished { effect },
        (Trigger::BanishedIgnition, _) => |effect| P::BanishedIgnition { effect },
        (Trigger::BanishedQuick, _) => |effect| P::BanishedQuick { effect },
        (Trigger::WhenMilled, _) => |effect| P::WhenMilled { effect },
        (Trigger::WhenOpponentMilled, _) => |effect| P::WhenOpponentMilled { effect },
        (Trigger::AtTurnStart, _) => |effect| P::AtTurnStart { effect },
        (Trigger::TagIn, _) => |effect| P::TagIn { effect },
        (Trigger::BanishFromGraveyard, _) => |effect| P::BanishFromGraveyard { effect },
        (Trigger::Ignition, _) => |effect| P::Ignition { effect },
        (Trigger::Quick, _) => |effect| P::Quick { effect },
        (Trigger::WouldBeDestroyed, _) => |effect| P::WouldBeDestroyed { effect },
        (Trigger::WhenOwnMonsterDestroyed, _) => |effect| P::WhenOwnMonsterDestroyed { effect },
        (Trigger::WhenOpponentSpecialSummons, _) => {
            |effect| P::WhenOpponentSpecialSummons { effect }
        }
        (Trigger::WhenOwnMonsterDestroysByBattle, _) => {
            |effect| P::WhenOwnMonsterDestroysByBattle { effect }
        }
        (Trigger::OnLifePaid, _) => |effect| P::OnLifePaid { effect },
        (Trigger::OnLifeRegained, _) => |effect| P::OnLifeRegained { effect },
        (Trigger::WhenDrawn, _) => |effect| P::WhenDrawn { effect },
        (Trigger::WhenAttacked, _) => |effect| P::WhenAttacked { effect },
        (Trigger::OnActivate | Trigger::Continuous, _) => return None,
    })
}
