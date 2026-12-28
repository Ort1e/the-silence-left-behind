//! The keys of `describe.ron`, declared (`phrases!`): one variant per phrase, its fields the values. `describe`
//! fills them.

use super::ValueKey;
use crate::lang::keys::Key;

mod action;
mod card;
mod filter;
mod run;
mod sentence;
pub(crate) use action::*;
pub(crate) use card::*;
pub(crate) use filter::*;
pub(crate) use run::*;
pub(crate) use sentence::*;

/// The keys of every phrase.
pub(crate) fn phrase_keys() -> impl Iterator<Item = &'static Key<ValueKey>> {
    let groups = [
        FilterPhrase::KEYS,
        ZonesPhrase::KEYS,
        MaterialsPhrase::KEYS,
        ActionPhrase::KEYS,
        CounterPhrase::KEYS,
        OwnPhrase::KEYS,
        CostPhrase::KEYS,
        SentencePhrase::KEYS,
        TriggerPhrase::KEYS,
        KindPhrase::KEYS,
        CardPhrase::KEYS,
        HintPhrase::KEYS,
        KeywordPhrase::KEYS,
        FormsPhrase::KEYS,
        RelicPhrase::KEYS,
        OutcomePhrase::KEYS,
        GainPhrase::KEYS,
        WindowPhrase::KEYS,
        PromptPhrase::KEYS,
    ];
    groups.into_iter().flatten()
}
