//! The stops of a run's map: a chest, a rest site, an event.

use super::cards::{CardAbout, DeckPick, OfferCard, deck_views};
use crate::Session;
use crate::text::{CardVerb, Stop};
use crate::view::relic_text;
use duel_core::content::{EventChoice, EventDef, EventOutcome};
use duel_core::describe::{choice_text, gain_text};
use duel_core::run::{EventStep, RestStep, Run, RunState};

/// A chest: the relic found, if it isn't empty.
pub struct ChestView {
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
    fn swap(s: &Session, run: &Run) -> StopView {
        StopView::pick(s, Stop::PickSwap, run.swappable(&s.content))
    }

    fn pick(s: &Session, hint: Stop, can: impl IntoIterator<Item = duel_core::CardId>) -> StopView {
        StopView::Pick(DeckPick {
            hint: s.say(hint),
            deck: deck_views(s, &s.run_deck()),
            can: can.into_iter().collect(),
        })
    }

    fn offer(s: &Session, offer: &[duel_core::CardId]) -> StopView {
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
        title: String,
        rest: (String, String),
        prepare: (String, String),
    },
    Done {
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
                title,
                gain: gain_text(s.voice().language(), &s.content, &run.archetype, gain),
            },
            RestStep::Choose => {
                let heal = match run.rest_heal(&s.content) {
                    0 => s.say(Stop::FullLife),
                    n => s.say(Stop::Recover { n }),
                };
                RestView::Choose {
                    title,
                    rest: (s.say(Stop::Rest), heal),
                    prepare: (s.say(Stop::Prepare), s.say(Stop::SwapHint)),
                }
            }
        })
    }
}

/// A choice of an event: its button, what it does, the cards it names.
pub struct ChoiceOption {
    pub label: String,
    pub does: String,
    pub cards: Vec<CardAbout>,
    /// Said if it costs the last life.
    pub kills: Option<String>,
}

pub enum EventStopView {
    Choose {
        name: String,
        story: String,
        choices: Vec<ChoiceOption>,
    },
    Card {
        name: String,
        card: StopView,
        verb: CardVerb,
    },
    /// Over: what it gave.
    Done {
        name: String,
        story: String,
        gains: Vec<String>,
    },
}

impl EventStopView {
    pub fn of(s: &Session) -> Option<EventStopView> {
        let run = s.flow.run()?;
        let RunState::Event(state) = &run.state else {
            return None;
        };
        let event = s.content.event(&state.event)?;
        let name = s.content.event_name(s.lang(), event).to_owned();
        let story = || s.content.event_text(s.lang(), event).to_owned();
        let card = |name, card, verb| EventStopView::Card { name, card, verb };
        Some(match &state.step {
            EventStep::Choose => EventStopView::Choose {
                story: story(),
                choices: choices(s, run, event),
                name,
            },
            EventStep::Remove => {
                let can = run.removable(&s.content);
                card(
                    name,
                    StopView::pick(s, Stop::PickRemove, can),
                    CardVerb::Remove,
                )
            }
            EventStep::Swap => card(name, StopView::swap(s, run), CardVerb::Swap),
            EventStep::Staple(offer)
            | EventStep::Rare(offer)
            | EventStep::SwapOffer { cards: offer, .. } => {
                card(name, StopView::offer(s, offer), CardVerb::Take)
            }
            EventStep::Done => EventStopView::Done {
                story: story(),
                gains: state
                    .gains
                    .iter()
                    .map(|gain| gain_text(s.voice().language(), &s.content, &run.archetype, gain))
                    .collect(),
                name,
            },
        })
    }
}

fn choices(s: &Session, run: &Run, event: &EventDef) -> Vec<ChoiceOption> {
    let one = |(i, choice): (usize, &EventChoice)| {
        let kills = run.choice_kills(&s.content, choice);
        ChoiceOption {
            label: s.content.choice_label(s.lang(), event, i).to_owned(),
            does: choice_text(s.voice().language(), &s.content, choice),
            cards: given(s, choice),
            kills: kills.then(|| s.say(Stop::Kills)),
        }
    };
    event.choices.iter().enumerate().map(one).collect()
}

/// The cards a choice names.
fn given(s: &Session, choice: &EventChoice) -> Vec<CardAbout> {
    let ids = choice.outcomes.iter().filter_map(|o| match o {
        EventOutcome::Card(id) => s.content.cards.find(id),
        _ => None,
    });
    ids.map(|id| CardAbout::of(s, id)).collect()
}
