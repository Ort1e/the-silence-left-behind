//! What happens in the fight, one sentence per fact: the question bar. The card's grammatical
//! gender is unknown, so French never agrees with it.

use super::{Line, Say, Voice};
use duel_core::{CardId, Who};

/// Built from an event by `session::story`. Facts, not names: the language can change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Told {
    Activates {
        who: Who,
        card: CardId,
    },
    UsesPower {
        /// Its id.
        power: String,
    },
    /// `target: None`: the attack is direct.
    Attacks {
        who: Who,
        card: CardId,
        target: Option<Attacked>,
    },
    Summoned {
        who: Who,
        card: CardId,
    },
    SetsMonster {
        who: Who,
    },
    SetsCard {
        who: Who,
    },
    TurnsUp {
        who: Who,
        card: CardId,
    },
    TurnsDown {
        who: Who,
        card: CardId,
    },
    ToHand {
        card: CardId,
    },
    ToGraveyard {
        who: Who,
        card: CardId,
    },
    Banished {
        who: Who,
        card: CardId,
    },
    ToDeck {
        who: Who,
        card: CardId,
    },
    LeavesField {
        who: Who,
        card: CardId,
    },
    Negated {
        card: CardId,
        by: Option<CardId>,
    },
    Damage {
        who: Who,
        amount: i32,
        left: i32,
    },
    /// Life paid as a cost.
    Pays {
        who: Who,
        amount: i32,
        left: i32,
    },
    Recovers {
        who: Who,
        amount: i32,
    },
    Fatigue {
        who: Who,
        count: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Attacked {
    Monster(CardId),
    FaceDown,
}

super::keys::keys! { "Told";
/// `...Enemy`: the enemy does it, or its card.
pub(super) enum Sentence {
    Activates { name: String },
    ActivatesEnemy { name: String },
    UsesPower { name: String },
    AttacksDirectly { name: String },
    AttacksDirectlyEnemy { name: String },
    AttacksMonster { name: String, target: String },
    AttacksMonsterEnemy { name: String, target: String },
    AttacksFaceDown { name: String },
    AttacksFaceDownEnemy { name: String },
    Summoned { name: String },
    SummonedEnemy { name: String },
    SetsMonster,
    SetsMonsterEnemy,
    SetsCard,
    SetsCardEnemy,
    TurnsUp { name: String },
    TurnsUpEnemy { name: String },
    TurnsDown { name: String },
    TurnsDownEnemy { name: String },
    ToHand { name: String },
    ToGraveyard { name: String },
    ToGraveyardEnemy { name: String },
    Banished { name: String },
    BanishedEnemy { name: String },
    ToDeck { name: String },
    ToDeckEnemy { name: String },
    LeavesField { name: String },
    LeavesFieldEnemy { name: String },
    Negated { name: String },
    NegatedBy { name: String, by: String },
    Damage { amount: i32, left: i32 },
    DamageEnemy { amount: i32, left: i32 },
    Pays { amount: i32, left: i32 },
    PaysEnemy { amount: i32, left: i32 },
    Recovers { amount: i32 },
    RecoversEnemy { amount: i32 },
    Fatigue { count: u32 },
    FatigueEnemy { count: u32 },
}}

/// The sentence of the player, or the enemy's.
macro_rules! whose {
    ($who:expr, $you:ident / $enemy:ident { $($f:ident $(: $e:expr)?),* }) => {
        match $who {
            Who::Player => Sentence::$you { $($f $(: $e)?),* },
            Who::Enemy => Sentence::$enemy { $($f $(: $e)?),* },
        }
    };
}

impl Say for Told {
    fn line(self, v: Voice) -> Line {
        let sentence = match self {
            Told::Activates { who, card } => {
                whose!(who, Activates / ActivatesEnemy { name: v.card(card) })
            }
            Told::UsesPower { power } => Sentence::UsesPower {
                name: v.power_of(&power),
            },
            Told::Attacks { who, card, target } => match target {
                None => whose!(
                    who,
                    AttacksDirectly / AttacksDirectlyEnemy { name: v.card(card) }
                ),
                Some(Attacked::Monster(target)) => {
                    let target = v.card(target);
                    whose!(
                        who,
                        AttacksMonster
                            / AttacksMonsterEnemy {
                                name: v.card(card),
                                target
                            }
                    )
                }
                Some(Attacked::FaceDown) => {
                    whose!(
                        who,
                        AttacksFaceDown / AttacksFaceDownEnemy { name: v.card(card) }
                    )
                }
            },
            Told::Summoned { who, card } => {
                whose!(who, Summoned / SummonedEnemy { name: v.card(card) })
            }
            Told::SetsMonster { who } => whose!(who, SetsMonster / SetsMonsterEnemy {}),
            Told::SetsCard { who } => whose!(who, SetsCard / SetsCardEnemy {}),
            Told::TurnsUp { who, card } => {
                whose!(who, TurnsUp / TurnsUpEnemy { name: v.card(card) })
            }
            Told::TurnsDown { who, card } => {
                whose!(who, TurnsDown / TurnsDownEnemy { name: v.card(card) })
            }
            Told::ToHand { card } => Sentence::ToHand { name: v.card(card) },
            Told::ToGraveyard { who, card } => {
                whose!(who, ToGraveyard / ToGraveyardEnemy { name: v.card(card) })
            }
            Told::Banished { who, card } => {
                whose!(who, Banished / BanishedEnemy { name: v.card(card) })
            }
            Told::ToDeck { who, card } => whose!(who, ToDeck / ToDeckEnemy { name: v.card(card) }),
            Told::LeavesField { who, card } => {
                whose!(who, LeavesField / LeavesFieldEnemy { name: v.card(card) })
            }
            Told::Negated { card, by: Some(by) } => Sentence::NegatedBy {
                name: v.card(card),
                by: v.card(by),
            },
            Told::Negated { card, by: None } => Sentence::Negated { name: v.card(card) },
            Told::Damage { who, amount, left } => {
                whose!(who, Damage / DamageEnemy { amount, left })
            }
            Told::Pays { who, amount, left } => {
                whose!(who, Pays / PaysEnemy { amount, left })
            }
            Told::Recovers { who, amount } => whose!(who, Recovers / RecoversEnemy { amount }),
            Told::Fatigue { who, count } => whose!(who, Fatigue / FatigueEnemy { count }),
        };
        sentence.line(v)
    }
}

#[cfg(test)]
mod tests;
