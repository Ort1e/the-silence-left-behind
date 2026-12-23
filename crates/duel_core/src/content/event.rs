//! The run's events: `data/events.ron` (docs/design/biome-deep-forest.md, "Events").

use super::Content;
use crate::card::CardId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventDef {
    pub id: String,
    pub choices: Vec<EventChoice>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventChoice {
    /// In order. A question to the player (`asks`) comes last.
    pub outcomes: Vec<EventOutcome>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventOutcome {
    /// Starting life won (up to the maximum) or lost (at 0 the run is lost).
    Life(i32),
    /// The player removes a card of the deck.
    RemoveCard,
    /// This event card joins the deck.
    Card(String),
    /// The player takes one of this many random generic staples.
    PickStaple(usize),
    /// A random power the run doesn't own; a card removal if there is none.
    UnlockPower,
    /// A random generic relic the run doesn't own.
    GenericRelic,
    /// The player picks a card of the deck, then swaps it for one of those a rest site would offer (same rarity and
    /// kind, `reward.swap_offered` of them). Nothing happens if no card of the deck can be swapped.
    SwapCard,
    /// The player takes one of this many random Rare cards of the class's reward pool. Nothing happens if the pool has
    /// no Rare card (none that fits the Vestiges).
    PickRare(usize),
    /// A curse (`CardDef::curse`) joins the deck: no choice, no way to refuse.
    GainCurse,
    /// Memory shards won: (min, max), drawn from the run's seed.
    Shards(u32, u32),
    /// Nothing happens: a choice that leaves.
    Nothing,
}

impl EventOutcome {
    /// It can end with a question to the player.
    pub fn asks(&self) -> bool {
        matches!(
            self,
            EventOutcome::RemoveCard
                | EventOutcome::PickStaple(_)
                | EventOutcome::UnlockPower
                | EventOutcome::SwapCard
                | EventOutcome::PickRare(_)
        )
    }
}

impl Content {
    pub fn event(&self, id: &str) -> Option<&EventDef> {
        self.events.iter().find(|e| e.id == id)
    }
}

/// Something an event gave or took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gain {
    /// The change of the starting life (0 at full life).
    Life(i32),
    Removed(CardId),
    /// A rest site's swap: the card given up and the one taken in its place.
    Swapped {
        from: CardId,
        to: CardId,
    },
    Card(CardId),
    Power(String),
    /// No power left to give: a card reward, offered once the event is left.
    CardReward,
    /// `None`: every relic is owned already.
    Relic(Option<String>),
    /// Memory shards won.
    Shards(u32),
    /// A card question with nothing to pick: no card to swap, or no Rare to take.
    Nothing,
}
