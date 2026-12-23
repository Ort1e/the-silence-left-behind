//! The text of the events' choices and of what they gave.

use super::{action_text, capitalize};
use crate::content::{Content, EventChoice, EventOutcome, Gain};
use crate::lang::Language;
use crate::lang::phrases::{GainPhrase, OutcomePhrase};

/// "Lose 600 Life Points. Add Black Water to your deck."
pub fn choice_text(l: &Language, c: &Content, choice: &EventChoice) -> String {
    let outcomes = choice.outcomes.iter();
    let parts: Vec<String> = outcomes.map(|o| l.say(outcome(l, c, o))).collect();
    parts.join(" ")
}

fn outcome(l: &Language, c: &Content, o: &EventOutcome) -> OutcomePhrase {
    match o {
        EventOutcome::Life(n) if *n < 0 => OutcomePhrase::LoseLife { n: -n },
        EventOutcome::Life(n) => OutcomePhrase::RecoverLife { n: *n },
        EventOutcome::RemoveCard => OutcomePhrase::RemoveCard,
        EventOutcome::Card(id) => {
            let name = c.cards.find(id).map(|x| c.card_name(l.lang, x));
            OutcomePhrase::AddCard {
                card: name.unwrap_or(id).to_owned(),
            }
        }
        EventOutcome::PickStaple(n) => OutcomePhrase::PickStaple { n: *n },
        EventOutcome::UnlockPower => OutcomePhrase::UnlockPower,
        EventOutcome::GenericRelic => OutcomePhrase::GenericRelic,
        EventOutcome::SwapCard => OutcomePhrase::SwapCard {
            n: c.rules.reward.swap_offered,
        },
        EventOutcome::PickRare(n) => OutcomePhrase::PickRare { n: *n },
        EventOutcome::GainCurse => OutcomePhrase::GainCurse,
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
                    action: capitalize(&action_text(l, &p.action)),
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
        Gain::Nothing => GainPhrase::Nothing,
    })
}
