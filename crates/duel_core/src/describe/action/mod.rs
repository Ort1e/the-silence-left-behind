//! What an action does ("special summon 1 Dirgewrought monster from your deck.").

use super::filter::zones_text;
use crate::card::{Action, CounterSource, Filter};
use crate::lang::Language;
use crate::lang::phrases::{
    ActionPhrase, Cards, CounterPhrase, Monsters, Mood, OwnPhrase, SentencePhrase,
};
use crate::util::capitalize;

/// This many banished cards are all of them.
use crate::card::ALL;

/// What an action does, lowercase, ending with a period.
pub fn action_text(l: &Language, a: &Action) -> String {
    l.say(SentencePhrase::End {
        text: text(l, a, Mood::Do),
    })
}

/// What several actions do in turn: `action_text` of each, the ones after the first capitalized.
pub fn actions_text(l: &Language, actions: &[Action]) -> String {
    let each = actions.iter().enumerate().map(|(i, a)| match i {
        0 => action_text(l, a),
        _ => capitalize(&action_text(l, a)),
    });
    each.collect::<Vec<_>>().join(" ")
}

/// One option of an effect, without its period ("deal 800 damage").
pub(crate) fn option_text(l: &Language, a: &Action) -> String {
    text(l, a, Mood::Do)
}

/// Without its period.
pub(super) fn text(l: &Language, a: &Action, mood: Mood) -> String {
    text_as(l, a, mood, false)
}

/// Without its period; `enemy`: as the enemy reads it, which has no deck but a pool.
#[expect(
    clippy::too_many_lines,
    reason = "one exhaustive match: a phrase per card-language word"
)]
pub(super) fn text_as(l: &Language, a: &Action, mood: Mood, enemy: bool) -> String {
    use ActionPhrase as P;
    let phrase = match a {
        Action::SpecialSummonFromDeck(f) => P::SpecialSummonFromDeck {
            monster: Monsters(f),
        },
        Action::SpecialSummonFromGraveyard(f) => P::SpecialSummonFromGraveyard {
            monster: Monsters(f),
        },
        Action::SearchDeck(f) => P::SearchDeck { card: Cards(f) },
        Action::SendFromDeckToGraveyard(f) => P::SendFromDeckToGraveyard { card: Cards(f) },
        Action::ShuffleBanishedIntoDeck {
            max,
            filter,
            draw,
            draw_min,
        } => {
            let shuffle = shuffle(*max, filter);
            match (*draw, *draw_min) {
                (0, _) => shuffle,
                (n, 0) => P::ThenDraw {
                    action: l.say_in(shuffle, mood),
                    n,
                },
                (n, min) => P::ThenDrawIfShuffled {
                    action: l.say_in(shuffle, mood),
                    min,
                    n,
                },
            }
        }
        Action::NegateAttack => P::NegateAttack,
        Action::SetAtk(n) => P::SetAtk { n: *n },
        Action::SetDef(n) => P::SetDef { n: *n },
        Action::BoostAtk { filter, amount } => P::BoostAtk {
            monster: Monsters(filter),
            n: *amount,
        },
        Action::BoostAllAtk { filter, amount } => P::BoostAllAtk {
            monster: Monsters(filter),
            n: *amount,
        },
        Action::BoostDef { filter, amount } => P::BoostDef {
            monster: Monsters(filter),
            n: *amount,
        },
        Action::EquipAtk(n) => P::EquipAtk { n: *n },
        Action::CounterBoost {
            filter,
            per_counter,
            max_counters,
            on,
        } => P::CounterBoost {
            source: l.say(source(*on)),
            max: max_counters.map_or(String::new(), |n| l.say(CounterPhrase::Max { n })),
            monster: Monsters(filter),
            n: *per_counter,
        },
        Action::NextPoolEarly => P::NextPoolEarly,
        Action::EvadeAndTagOut => P::EvadeAndTagOut,
        Action::BurnOnBattleDestroy(n) => P::BurnOnBattleDestroy { n: *n },
        Action::Draw(n) => P::Draw { n: *n },
        Action::NegateEffect => P::NegateEffect,
        Action::QuickGraveyardEffects(f) => P::QuickGraveyardEffects { card: Cards(f) },
        Action::AddBanishedToHand(f) => P::AddBanishedToHand { card: Cards(f) },
        Action::PickBanishedToHand(f) => P::PickBanishedToHand { card: Cards(f) },
        Action::SetFromDeck(f) => P::SetFromDeck { card: Cards(f) },
        Action::SetFromDeckOrGraveyard(f) => P::SetFromDeckOrGraveyard { card: Cards(f) },
        Action::DestroyCards {
            zones,
            count: 0 | 1,
        } => P::Destroy {
            zones: zones_text(l, *zones, false),
        },
        Action::DestroyCards { zones, count } => P::DestroyUpTo {
            n: *count,
            zones: zones_text(l, *zones, true),
        },
        Action::DestroyAll { zones } => P::DestroyAll {
            zones: zones_text(l, *zones, true),
        },
        Action::BanishCards { zones } => P::Banish {
            zones: zones_text(l, *zones, false),
        },
        Action::AttachBanished(f) => P::AttachBanished { card: Cards(f) },
        Action::OneOf(list) => {
            let all = list.iter().map(|a| text_as(l, a, mood, enemy));
            let or = |first, second| l.say(P::Or { first, second });
            return all.reduce(or).unwrap_or_default();
        }
        Action::OpponentChooses(list) => {
            // "choisit : infliger…": the options in the infinitive.
            let all = list.iter().map(|a| text_as(l, a, Mood::Can, enemy));
            let or = |first, second| l.say(P::Or { first, second });
            P::OpponentChooses {
                options: all.reduce(or).unwrap_or_default(),
            }
        }
        Action::DetachInstead => P::DetachInstead,
        Action::UnequipInstead => P::UnequipInstead,
        Action::CortegeSummonFromGraveyard => P::CortegeSummonFromGraveyard,
        Action::CortegeSummonFewer => P::CortegeSummonFewer,
        Action::CortegeSummonBanished => P::CortegeSummonBanished,
        Action::TargetTurnAtk(n) => P::TargetTurnAtk { n: *n },
        Action::BanishFromOpponentGraveyard => P::BanishFromOpponentGraveyard,
        Action::BanishTopOfDeck(n) => P::BanishTopOfDeck { n: *n },
        Action::MillTopOfDeck(n) => P::MillTopOfDeck { n: *n },
        Action::MillSelf(n) => P::MillSelf { n: *n },
        Action::AmalgamFromGraveyard => P::AmalgamFromGraveyard,
        Action::Burn(n) => P::Burn { n: *n },
        Action::BurnIfOpponentNoMonsters(n) => P::BurnIfOpponentNoMonsters { n: *n },
        Action::BurnHalfDestroyedAtk => P::BurnHalfDestroyedAtk,
        Action::Piercing => P::Piercing,
        Action::TurnBoostAtk { filter, amount } => P::TurnBoostAtk {
            monster: Monsters(filter),
            n: *amount,
        },
        Action::ExtraAttack => P::ExtraAttack,
        Action::OneAttacker => P::OneAttacker,
        Action::CannotAttackThisTurn => P::CannotAttackThisTurn,
        Action::HoldSummoned => P::HoldSummoned,
        Action::DestroyNegated => P::DestroyNegated,
        Action::NegateSpellTrap => P::NegateSpellTrap,
        Action::BlockAttack => P::BlockAttack,
        Action::SummonFromPool(f) => P::SummonFromPool {
            monster: Monsters(f),
        },
        Action::AmalgamSummon => P::AmalgamSummon,
        Action::HalveOpponentAtk => P::HalveOpponentAtk,
        Action::HalveAttackerAtk => P::HalveAttackerAtk,
        Action::ReturnAttackerOrHalve(n) => P::ReturnAttackerOrHalve { n: *n },
        Action::BurnEachTurn(n) => P::BurnEachTurn { n: *n },
        Action::AttackToll(n) => P::AttackToll { n: *n },
        Action::ReflectAttack => P::ReflectAttack,
        Action::SpecialSummonSelf => P::SpecialSummonSelf,
        Action::MustNormalSummon => P::MustNormalSummon,
        Action::DestroySelf => P::DestroySelf,
        Action::FlipFaceDown => P::FlipFaceDown,
        Action::NegateMonster => P::NegateMonster,
        Action::Unearth(1) => P::Unearth,
        Action::Unearth(n) => P::UnearthMany { n: *n },
        Action::BoostPerAlly { filter, amount } => P::BoostPerAlly {
            monster: Monsters(filter),
            n: *amount,
        },
        Action::ProtectAllies(f) => P::ProtectAllies {
            monster: Monsters(f),
        },
        Action::GainLife(n) => P::GainLife { n: *n },
        Action::ReturnToHand { zones } => P::ReturnToHand {
            zones: zones_text(l, *zones, false),
        },
        Action::CannotAttackNextTurn => P::CannotAttackNextTurn,
        Action::ReturnBanished => P::ReturnBanished,
        Action::Accord => P::Accord,
        Action::BanishFromDeck(f) if enemy => P::BanishFromPool {
            monster: Monsters(f),
        },
        Action::BanishFromDeck(f) => P::BanishFromDeck {
            monster: Monsters(f),
        },
        Action::BanishFromOwnGraveyard(f) => P::BanishFromOwnGraveyard {
            monster: Monsters(f),
        },
        Action::BanishDestroyed(f) => P::BanishDestroyed {
            monster: Monsters(f),
        },
        Action::BanishOpponentDestroyed(f) => P::BanishOpponentDestroyed {
            monster: Monsters(f),
        },
        Action::BoostOnReturn(n) => P::BoostOnReturn { n: *n },
        Action::SelfAtk(n) => P::SelfAtk { n: *n },
        Action::AddCounter { max } => P::AddCounter { max: *max },
        Action::BurnCounters(n) => P::BurnCounters { n: *n },
        Action::DestroyAttacker => P::DestroyAttacker,
    };
    l.say_in(phrase, mood)
}

fn shuffle(max: u8, filter: &Filter) -> ActionPhrase<'_> {
    let card = Cards(filter);
    if max < ALL {
        ActionPhrase::ShuffleUpTo { n: max, card }
    } else if *filter == Filter::default() {
        ActionPhrase::ShuffleAllAny
    } else {
        ActionPhrase::ShuffleAll { card }
    }
}

fn source(on: CounterSource) -> CounterPhrase {
    match on {
        CounterSource::TagOut => CounterPhrase::TagOut,
        CounterSource::OwnTurnStart => CounterPhrase::OwnTurnStart,
        CounterSource::OwnSummon => CounterPhrase::OwnSummon,
        CounterSource::Emerge => CounterPhrase::Emerge,
        CounterSource::Returned => CounterPhrase::Returned,
        CounterSource::Banished => CounterPhrase::Banished,
        CounterSource::Milled => CounterPhrase::Milled,
    }
}

/// A continuous action that reads differently on a monster than on a spell.
pub(super) fn monster_text(l: &Language, a: &Action) -> Option<String> {
    let phrase = match a {
        Action::Piercing => OwnPhrase::Piercing,
        Action::BoostAtk { filter, amount } => OwnPhrase::BoostAtk {
            monster: Monsters(filter),
            n: *amount,
        },
        Action::BoostDef { filter, amount } => OwnPhrase::BoostDef {
            monster: Monsters(filter),
            n: *amount,
        },
        Action::BoostPerAlly { filter, amount } => OwnPhrase::BoostPerAlly {
            monster: Monsters(filter),
            n: *amount,
        },
        _ => return None,
    };
    Some(l.say(phrase))
}
