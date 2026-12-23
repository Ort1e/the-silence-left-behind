//! What a face-down card shows of itself.

use crate::card::{CardDef, Emerge, Kind, Trigger};
use crate::lang::Language;
use crate::lang::phrases::HintPhrase;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hint {
    Emerges(Emerge),
    /// A trap: what it reacts to.
    Attacks,
    Effects,
    Destruction,
    Summons,
}

/// What the player sees of a face-down trap or monster; `None` for other cards.
pub fn hint(d: &CardDef) -> Option<Hint> {
    if let Some(e) = d.burrow {
        return Some(Hint::Emerges(e));
    }
    if d.kind != Kind::Trap {
        return None;
    }
    d.effects.first().and_then(|e| match e.trigger {
        Trigger::WhenEnemyAttacks => Some(Hint::Attacks),
        Trigger::WhenEnemyMonsterEffect | Trigger::WhenEnemySpell => Some(Hint::Effects),
        Trigger::WhenOwnMonsterDestroyed | Trigger::WhenOwnMonsterDestroysByBattle => {
            Some(Hint::Destruction)
        }
        Trigger::WhenOpponentSpecialSummons => Some(Hint::Summons),
        _ => None,
    })
}

/// "Reacts to attacks", "Emerges if attacked".
pub fn hint_text(l: &Language, h: &Hint) -> String {
    l.say(match h {
        Hint::Emerges(Emerge::Attacked) => HintPhrase::EmergesAttacked,
        Hint::Emerges(Emerge::AllyDestroyed) => HintPhrase::EmergesAllyDestroyed,
        Hint::Emerges(Emerge::TurnStart) => HintPhrase::EmergesTurnStart,
        Hint::Attacks => HintPhrase::Attacks,
        Hint::Effects => HintPhrase::Effects,
        Hint::Destruction => HintPhrase::Destruction,
        Hint::Summons => HintPhrase::Summons,
    })
}
