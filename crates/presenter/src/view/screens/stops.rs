//! The stops of a run's map: a chest, a rest site, and the card picking an event shares (`event.rs`).

use super::cards::{DeckPick, OfferCard, deck_views};
use super::scene::SceneView;
use crate::Session;
use crate::scene::moments;
use crate::text::{CardVerb, Stop};
use crate::view::relic_text;
use duel_core::describe::gain_text;
use duel_core::run::{RestStep, Run, RunState};

/// A chest: the relic found, if it isn't empty.
pub struct ChestView {
    pub scene: SceneView,
    pub title: String,
    pub relic: Option<RelicFound>,
    /// Said of an empty chest.
    pub empty: String,
}

pub struct RelicFound {
    pub name: String,
    pub text: String,
    pub passive: String,
    pub take: String,
    pub leave: String,
}

impl ChestView {
    pub fn of(s: &Session) -> Option<ChestView> {
        let run = s.flow.run()?;
        let RunState::Chest(found) = &run.state else {
            return None;
        };
        let relic = found
            .as_deref()
            .and_then(|id| s.content.relic(&run.archetype, id));
        Some(ChestView {
            scene: SceneView::of(s, moments::CHEST),
            title: s.say(Stop::AChest),
            relic: relic.map(|r| {
                let name = s.voice().relic(r);
                RelicFound {
                    text: relic_text(s.voice(), r),
                    passive: s.say(Stop::RelicsPassive),
                    take: s.say(Stop::TakeRelic { name: name.clone() }),
                    leave: s.say(Stop::LeaveRelic),
                    name,
                }
            }),
            empty: s.say(Stop::EmptyChest),
        })
    }
}

/// What a rest site and an event have in common: picking a card.
pub enum StopView {
    /// A card of the deck is to be picked.
    Pick(DeckPick),
    /// One of the cards offered.
    Offer {
        line: String,
        offer: Vec<OfferCard>,
        take: CardVerb,
    },
}

impl StopView {
    pub(super) fn swap(s: &Session, run: &Run) -> StopView {
        StopView::pick(s, Stop::PickSwap, run.swappable(&s.content))
    }

    pub(super) fn pick(
        s: &Session,
        hint: Stop,
        can: impl IntoIterator<Item = duel_core::CardId>,
    ) -> StopView {
        StopView::Pick(DeckPick {
            hint: s.say(hint),
            deck: deck_views(s, &s.run_deck()),
            can: can.into_iter().collect(),
        })
    }

    pub(super) fn offer(s: &Session, offer: &[duel_core::CardId]) -> StopView {
        StopView::Offer {
            line: s.say(Stop::PickEventCard),
            offer: OfferCard::of(s, offer),
            take: CardVerb::Take,
        }
    }
}

pub enum RestView {
    /// Swapping a card.
    Card {
        title: String,
        card: StopView,
        verb: CardVerb,
    },
    /// Rest or swap: a button and what it does.
    Choose {
        scene: SceneView,
        title: String,
        rest: (String, String),
        prepare: (String, String),
    },
    Done {
        scene: SceneView,
        title: String,
        gain: String,
    },
}

impl RestView {
    pub fn of(s: &Session) -> Option<RestView> {
        let run = s.flow.run()?;
        let RunState::Rest(step) = &run.state else {
            return None;
        };
        let title = s.say(Stop::Campfire);
        let scene = SceneView::of(s, moments::REST);
        Some(match step {
            RestStep::Swap => RestView::Card {
                title,
                card: StopView::swap(s, run),
                verb: CardVerb::Swap,
            },
            RestStep::Offer { cards, .. } => RestView::Card {
                title,
                card: StopView::offer(s, cards),
                verb: CardVerb::Take,
            },
            RestStep::Done(gain) => RestView::Done {
                scene,
                title,
                gain: gain_text(s.voice().language(), &s.content, &run.archetype, gain),
            },
            RestStep::Choose => {
                let heal = match run.rest_heal(&s.content) {
                    0 => s.say(Stop::FullLife),
                    n => s.say(Stop::Recover { n }),
                };
                RestView::Choose {
                    scene,
                    title,
                    rest: (s.say(Stop::Rest), heal),
                    prepare: (s.say(Stop::Prepare), s.say(Stop::SwapHint)),
                }
            }
        })
    }
}
