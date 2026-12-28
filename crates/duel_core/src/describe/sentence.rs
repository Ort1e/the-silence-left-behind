//! An effect as a block: a header line (when, how often, whether it is a choice), then its cost and what it does,
//! a line each. A card with two blocks or more numbers them.

use super::{action, capitalize, cost};
use crate::card::{Action, Effect, Trigger};
use crate::lang::Language;
use crate::lang::phrases::{Mood, SentencePhrase, TriggerPhrase};

/// What comes before the lines under a numbered block, as wide as the number.
const INDENT: &str = "   ";

/// The parts of an effect, each said: what goes in its header, what is paid, what it does.
pub(super) struct Block {
    head: Vec<String>,
    optional: bool,
    costs: Vec<String>,
    effect: String,
}

impl Block {
    /// The block's lines; `n`: its number, on a card that has others.
    pub(super) fn lines(self, l: &Language, n: Option<u8>) -> String {
        let mut lines: Vec<String> = Vec::new();
        let head = self
            .head
            .into_iter()
            .reduce(|first, second| l.say(SentencePhrase::Join { first, second }));
        if let Some(mut text) = head {
            if self.optional {
                text = l.say(SentencePhrase::Optional { text });
            }
            lines.push(capitalize(&text));
        }
        let cost = self
            .costs
            .into_iter()
            .reduce(|first, second| l.say(SentencePhrase::AndCost { first, second }));
        lines.extend(cost.map(|cost| l.say(SentencePhrase::CostLine { cost })));
        lines.push(l.say(SentencePhrase::EffectLine {
            effect: self.effect,
        }));
        if let Some(n) = n {
            for (i, line) in lines.iter_mut().enumerate() {
                *line = match i {
                    0 => l.say(SentencePhrase::Numbered {
                        n,
                        text: std::mem::take(line),
                    }),
                    _ => format!("{INDENT}{line}"),
                };
            }
        }
        lines.join("\n")
    }
}

/// A card text on one line, for a table or a list.
pub fn one_line(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    lines.join(" / ")
}

/// One effect as a block, e.g. "On summon (optional)" then "Effect: draw 1.".
pub fn effect_text(l: &Language, e: &Effect) -> String {
    block(l, e, e.mandatory, false, false).lines(l, None)
}

/// `always`: its controller has no choice ("must", and every enemy card), so never "optional". `enemy`: in the
/// enemy's hands (no deck: its pool). `monster`: on a monster, where some lasting effects are about it.
pub(super) fn block(l: &Language, e: &Effect, always: bool, enemy: bool, monster: bool) -> Block {
    let optional = !always
        && e.trigger == Trigger::OnSummon
        && !lasts(&e.action)
        && e.if_life_at_most.is_none();
    let own = monster
        .then(|| action::monster_text(l, &e.action))
        .flatten();
    let mut effect = own.unwrap_or_else(|| action::text_as(l, &e.action, Mood::Do, enemy));
    if matches!(e.action, Action::SelfAtk(_)) && e.trigger != Trigger::Continuous {
        effect = l.say(SentencePhrase::ThisTurn { effect });
    }
    let mut costs = Vec::new();
    if e.trigger == Trigger::BanishFromGraveyard {
        costs.push(l.say(SentencePhrase::BanishThisCard));
    }
    costs.extend(e.cost.as_ref().map(|c| cost::text(l, c, Mood::Do)));

    let mut head = Vec::new();
    head.extend(header(l, e));
    if let Some(n) = e.if_life_at_most {
        head.push(l.say(SentencePhrase::IfLifeAtMost { n }));
    }
    // A blocker and a protector answer once a turn by rule, written in their data or not.
    let by_rule = matches!(e.action, Action::BlockAttack | Action::ProtectAllies(_));
    if e.once_per_turn || by_rule {
        head.push(l.say(SentencePhrase::OncePerTurn));
    }
    if e.once_per_fight {
        head.push(l.say(SentencePhrase::OncePerFight));
    }
    Block {
        head,
        optional,
        costs,
        effect,
    }
}

/// A trap trigger that reads once for all its effects ("When the opponent attacks", then what it all does).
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

/// Whether `b` joins `a` in one block: the same trap trigger, nothing else said (no cost, no limit).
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

/// Effects that `joins` as one block: "negate the attack; destroy the attacking monster".
pub(super) fn joined(l: &Language, group: &[&Effect], enemy: bool) -> Block {
    let mut parts = group
        .iter()
        .map(|e| action::text_as(l, &e.action, Mood::Do, enemy));
    let first = parts.next().unwrap_or_default();
    let effect = parts.fold(first, |first, second| {
        l.say(SentencePhrase::Then { first, second })
    });
    Block {
        head: header(l, group[0]).into_iter().collect(),
        optional: false,
        costs: Vec::new(),
        effect,
    }
}

/// Turned on by the summon, but it reads as a lasting effect.
fn lasts(a: &Action) -> bool {
    matches!(a, Action::BurnOnBattleDestroy(_))
}

/// When the effect happens: the first part of its header. A spell's own effect has none.
fn header(l: &Language, e: &Effect) -> Option<String> {
    use TriggerPhrase as P;
    let phrase = match (&e.trigger, &e.action) {
        (Trigger::OnActivate, _) => return None,
        (Trigger::Continuous, _) => return Some(l.say(SentencePhrase::Permanent)),
        (Trigger::OnSummon, a) if lasts(a) => return Some(l.say(SentencePhrase::Permanent)),
        (Trigger::WhenEnemyAttacks, Action::EvadeAndTagOut) => P::Evade,
        (Trigger::WhenEnemyAttacks, _) => P::WhenEnemyAttacks,
        (Trigger::WhenEnemyMonsterEffect, _) => P::WhenEnemyMonsterEffect,
        (Trigger::WhenEnemySpell, _) => P::WhenEnemySpell,
        (Trigger::OnSummon, _) => P::OnSummon,
        (Trigger::OnEmerge, _) => P::OnEmerge,
        (Trigger::OnAllySummoned, _) => P::OnAllySummoned,
        (Trigger::OnAllyDestroyed, _) => P::OnAllyDestroyed,
        (Trigger::OnBanished, _) => P::OnBanished,
        (Trigger::BanishedIgnition, _) => P::BanishedIgnition,
        (Trigger::BanishedQuick, _) => P::BanishedQuick,
        (Trigger::WhenMilled, _) => P::WhenMilled,
        (Trigger::WhenOpponentMilled, _) => P::WhenOpponentMilled,
        (Trigger::AtTurnStart, _) => P::AtTurnStart,
        (Trigger::TagIn, _) => P::TagIn,
        (Trigger::BanishFromGraveyard, _) => P::BanishFromGraveyard,
        (Trigger::Ignition, _) => P::Ignition,
        (Trigger::Quick, _) => P::Quick,
        (Trigger::WouldBeDestroyed, _) => P::WouldBeDestroyed,
        (Trigger::WhenOwnMonsterDestroyed, _) => P::WhenOwnMonsterDestroyed,
        (Trigger::WhenOpponentSpecialSummons, _) => P::WhenOpponentSpecialSummons,
        (Trigger::WhenOwnMonsterDestroysByBattle, _) => P::WhenOwnMonsterDestroysByBattle,
        (Trigger::OnLifePaid, _) => P::OnLifePaid,
        (Trigger::OnLifeRegained, _) => P::OnLifeRegained,
        (Trigger::WhenDrawn, _) => P::WhenDrawn,
        (Trigger::WhenAttacked, _) => P::WhenAttacked,
    };
    Some(l.say(phrase))
}
