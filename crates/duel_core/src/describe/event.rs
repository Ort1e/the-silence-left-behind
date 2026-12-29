//! The text of the events' choices and of what they gave.

use super::{actions_text, capitalize};
use crate::content::{Content, EventChoice, EventOutcome, Gain};
use crate::lang::Language;
use crate::lang::phrases::{GainPhrase, OutcomePhrase};

/// "Lose 600 Life Points. 60%: Gain a random generic relic. 40%: Nothing happens."
pub fn choice_text(l: &Language, c: &Content, choice: &EventChoice) -> String {
    let mut parts = sentences(l, c, &choice.outcomes, choice.then.is_some());
    if let Some(odds) = &choice.odds {
        let sides = [
            (odds.percent, &odds.good),
            (100_u8.saturating_sub(odds.percent), &odds.bad),
        ];
        parts.extend(sides.map(|(percent, b)| {
            let mut does = sentences(l, c, &b.outcomes, b.then.is_some());
            if does.is_empty() {
                does.push(l.say(OutcomePhrase::Nothing));
            }
            l.say(OutcomePhrase::Chance {
                percent,
                does: does.join(" "),
            })
        }));
    }
    parts.join(" ")
}

/// The sentence of one outcome of a choice.
pub fn outcome_text(l: &Language, c: &Content, o: &EventOutcome) -> String {
    l.say(outcome(l, c, o))
}

/// Said of a choice that opens another page.
pub fn goes_on_text(l: &Language) -> String {
    l.say(OutcomePhrase::GoesOn)
}

/// One sentence for each outcome, then that the event goes on if it does.
fn sentences(l: &Language, c: &Content, outcomes: &[EventOutcome], goes_on: bool) -> Vec<String> {
    let mut out: Vec<String> = outcomes.iter().map(|o| outcome_text(l, c, o)).collect();
    if goes_on {
        out.push(goes_on_text(l));
    }
    out
}

/// "Gain the Twin Mirror: ..." (the id alone if no relic has it: `check` refuses that).
fn relic_outcome(l: &Language, c: &Content, id: &str) -> OutcomePhrase {
    let relic = c.relics.iter().find(|r| r.id == id);
    OutcomePhrase::NamedRelic {
        relic: relic.map_or(id, |r| c.relic_name(l.lang, r)).to_owned(),
        text: relic.map_or_else(String::new, |r| c.relic_text(l.lang, r)),
    }
}

fn outcome(l: &Language, c: &Content, o: &EventOutcome) -> OutcomePhrase {
    match o {
        EventOutcome::Life(n) if *n < 0 => OutcomePhrase::LoseLife { n: -n },
        EventOutcome::Life(n) => OutcomePhrase::RecoverLife { n: *n },
        EventOutcome::RemoveCard => OutcomePhrase::RemoveCard,
        EventOutcome::Card(id) | EventOutcome::GainCurse(id) => {
            let name = c.cards.find(id).map(|x| c.card_name(l.lang, x));
            OutcomePhrase::AddCard {
                card: name.unwrap_or(id).to_owned(),
            }
        }
        EventOutcome::PickStaple(n) => OutcomePhrase::PickStaple { n: *n },
        EventOutcome::UnlockPower => OutcomePhrase::UnlockPower,
        EventOutcome::GenericRelic => OutcomePhrase::GenericRelic,
        EventOutcome::Relic(id) => relic_outcome(l, c, id),
        EventOutcome::SwapCard => OutcomePhrase::SwapCard {
            n: c.rules.reward.swap_offered,
        },
        EventOutcome::PickRare(n) => OutcomePhrase::PickRare { n: *n },
        EventOutcome::PayShards(n) => OutcomePhrase::PayShards { n: *n },
        EventOutcome::CopyCard => OutcomePhrase::CopyCard,
        EventOutcome::NextFight(n) if *n < 0 => OutcomePhrase::EnemyLifeLower { n: -n },
        EventOutcome::NextFight(n) => OutcomePhrase::EnemyLifeHigher { n: *n },
        EventOutcome::Shards(min, max) => OutcomePhrase::GainShards {
            min: *min,
            max: *max,
        },
        EventOutcome::Nothing => OutcomePhrase::Nothing,
    }
}

/// "You unlock the power Finale: ..."
pub fn gain_text(l: &Language, c: &Content, archetype: &str, gain: &Gain) -> String {
    let name = |card: &usize| c.card_name(l.lang, *card).to_owned();
    l.say(match gain {
        Gain::Life(0) => GainPhrase::FullLife,
        Gain::Life(n) if *n < 0 => GainPhrase::LifeLost { n: -n },
        Gain::Life(n) => GainPhrase::LifeRecovered { n: *n },
        Gain::Removed(card) => GainPhrase::CardRemoved { card: name(card) },
        Gain::Swapped { from, to } => GainPhrase::CardSwapped {
            from: name(from),
            to: name(to),
        },
        Gain::Card(card) => GainPhrase::CardAdded { card: name(card) },
        Gain::Power(id) => {
            let a = c.archetype(archetype);
            match a.and_then(|a| a.powers.iter().find(|p| p.id == *id)) {
                Some(p) => GainPhrase::PowerUnlocked {
                    power: c.power_name(l.lang, p).to_owned(),
                    action: capitalize(&actions_text(l, &p.actions)),
                },
                None => GainPhrase::PowerUnknown { power: id.clone() },
            }
        }
        Gain::CardReward => GainPhrase::CardReward,
        Gain::Relic(None) => GainPhrase::EveryRelic,
        Gain::Relic(Some(id)) => match c.relic(archetype, id) {
            Some(r) => GainPhrase::RelicFound {
                relic: c.relic_name(l.lang, r).to_owned(),
                text: c.relic_text(l.lang, r),
            },
            None => GainPhrase::RelicUnknown { relic: id.clone() },
        },
        Gain::Shards(n) => GainPhrase::ShardsFound { n: *n },
        Gain::ShardsPaid(n) => GainPhrase::ShardsPaid { n: *n },
        Gain::NextFight(n) if *n < 0 => GainPhrase::EnemyLifeLower { n: -n },
        Gain::NextFight(n) => GainPhrase::EnemyLifeHigher { n: *n },
        Gain::Nothing => GainPhrase::Nothing,
    })
}
