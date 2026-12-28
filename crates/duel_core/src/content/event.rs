//! The run's events: `data/events.ron` (docs/design/biome-deep-forest.md, "Events").

use super::Content;
use crate::card::CardId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventDef {
    pub id: String,
    /// The choices of its first page.
    pub choices: Vec<EventChoice>,
    /// The other pages, opened by a choice (`then`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<EventPage>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventPage {
    pub id: String,
    /// None: an ending, its text goes with what the event gave.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<EventChoice>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventChoice {
    /// In order. A question to the player (`asks`) comes last.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outcomes: Vec<EventOutcome>,
    /// The page it opens (none: the event is over).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub then: Option<String>,
    /// A roll, after `outcomes`. Its branches open the next page, not `then`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub odds: Option<Odds>,
}

/// `good` happens `percent` times out of 100, else `bad`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Odds {
    pub percent: u8,
    pub good: Branch,
    pub bad: Branch,
}

/// One side of a roll.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Branch {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outcomes: Vec<EventOutcome>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub then: Option<String>,
}

impl EventDef {
    /// The choices of a page (`None`: the first one); none if the page doesn't exist.
    pub fn choices_on(&self, page: Option<&str>) -> &[EventChoice] {
        match page {
            None => &self.choices,
            Some(id) => {
                let page = self.pages.iter().find(|p| p.id == id);
                page.map_or(&[], |p| &p.choices)
            }
        }
    }

    /// Every page with its choices, the first one (`None`) first.
    pub fn every_page(&self) -> impl Iterator<Item = (Option<&str>, &[EventChoice])> {
        let first = (None, self.choices.as_slice());
        let others = self.pages.iter();
        std::iter::once(first).chain(others.map(|p| (Some(p.id.as_str()), p.choices.as_slice())))
    }

    /// How many pages were turned to reach `page` (`None`: the first one, 0).
    pub fn depth(&self, page: Option<&str>) -> usize {
        let mut reached: Vec<Option<&str>> = vec![None];
        for depth in 0..=self.pages.len() {
            if reached.contains(&page) {
                return depth;
            }
            let choices = reached.iter().flat_map(|&p| self.choices_on(p));
            reached = choices.flat_map(EventChoice::opens).map(Some).collect();
        }
        0
    }

    /// Every choice of every page.
    pub fn every_choice(&self) -> impl Iterator<Item = &EventChoice> {
        self.every_page().flat_map(|(_, choices)| choices)
    }
}

impl EventChoice {
    /// The two sides of its roll, if it has one.
    pub fn branches(&self) -> impl Iterator<Item = &Branch> {
        self.odds.iter().flat_map(|o| [&o.good, &o.bad])
    }

    /// All it can do, both sides of its roll included.
    pub fn every_outcome(&self) -> impl Iterator<Item = &EventOutcome> {
        let rolled = self.branches().flat_map(|b| &b.outcomes);
        self.outcomes.iter().chain(rolled)
    }

    /// The memory shards it costs.
    pub fn price(&self) -> u32 {
        let paid = self.outcomes.iter().map(|o| match o {
            EventOutcome::PayShards(n) => *n,
            _ => 0,
        });
        paid.sum()
    }

    /// The pages it can open.
    pub fn opens(&self) -> impl Iterator<Item = &str> {
        let rolled = self.branches().filter_map(|b| b.then.as_deref());
        self.then.as_deref().into_iter().chain(rolled)
    }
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
    /// This relic of `generic.ron`, the way to the event relics. Nothing if it is owned already.
    Relic(String),
    /// The player picks a card of the deck, then swaps it for one of those a rest site would offer (same rarity and
    /// kind, `reward.swap_offered` of them). Nothing happens if no card of the deck can be swapped.
    SwapCard,
    /// The player takes one of this many random Rare cards of the class's reward pool. Nothing happens if the pool has
    /// no Rare card (none that fits the Vestiges).
    PickRare(usize),
    /// This curse (`CardDef::curse`) joins the deck.
    GainCurse(String),
    /// Memory shards won: (min, max), drawn from the run's seed.
    Shards(u32, u32),
    /// The price of the choice, in memory shards: it can't be taken with fewer.
    PayShards(u32),
    /// The player picks a card of the deck (`Run::copyable`) and gets a second copy. Nothing happens if there is none.
    CopyCard,
    /// The next enemy fought starts with this many percent more (or less) life. Two of them add up.
    NextFight(i32),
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
                | EventOutcome::CopyCard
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
    /// Memory shards paid.
    ShardsPaid(u32),
    /// The next enemy's life, in percent more or less.
    NextFight(i32),
    /// A card question with nothing to pick: no card to swap, or no Rare to take.
    Nothing,
}
