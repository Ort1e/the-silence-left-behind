//! An event's screen: its page and choices as typed rows, the card picking that follows, what it gave. The rows
//! themselves are in `effects.rs`.

use super::effects::{EffectRow, gain_row, rows};
use super::scene::SceneView;
use super::stops::StopView;
use crate::Session;
use crate::text::{CardVerb, Stop};
use duel_core::content::{EventChoice, EventDef};
use duel_core::run::{EventStep, Risk, Run, RunState};

/// A choice of an event: its button and what it does.
pub struct ChoiceOption {
    pub label: String,
    /// What it surely does, costs first.
    pub rows: Vec<EffectRow>,
    pub odds: Option<OddsView>,
    /// Said if it costs, or can cost, the last life.
    pub kills: Option<String>,
    /// Why it can't be taken.
    pub refused: Option<String>,
}

/// A roll: `good` happens `percent` times out of 100, else `bad`.
#[derive(Debug, Clone, PartialEq)]
pub struct OddsView {
    pub percent: u8,
    pub good: Vec<EffectRow>,
    pub bad: Vec<EffectRow>,
}

pub enum EventStopView {
    Choose {
        scene: SceneView,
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
        scene: SceneView,
        name: String,
        story: String,
        gains: Vec<EffectRow>,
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
        let page = state.page.as_deref();
        let story = || s.content.event_text(s.lang(), event, page).to_owned();
        let card = |name, card, verb| EventStopView::Card { name, card, verb };
        Some(match &state.step {
            EventStep::Choose => EventStopView::Choose {
                scene: SceneView::of_event(s, run, (event, state)),
                story: story(),
                choices: choices(s, run, (event, page)),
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
            EventStep::Copy => {
                let can = run.copyable(&s.content);
                card(name, StopView::pick(s, Stop::PickCopy, can), CardVerb::Copy)
            }
            EventStep::Swap => card(name, StopView::swap(s, run), CardVerb::Swap),
            EventStep::Staple(offer)
            | EventStep::Rare(offer)
            | EventStep::SwapOffer { cards: offer, .. } => {
                card(name, StopView::offer(s, offer), CardVerb::Take)
            }
            EventStep::Done => EventStopView::Done {
                scene: SceneView::of_event(s, run, (event, state)),
                story: story(),
                gains: state
                    .gains
                    .iter()
                    .map(|gain| gain_row(s, &run.archetype, gain))
                    .collect(),
                name,
            },
        })
    }
}

fn choices(s: &Session, run: &Run, (event, page): (&EventDef, Option<&str>)) -> Vec<ChoiceOption> {
    let one = |(i, choice): (usize, &EventChoice)| {
        let kills = match run.choice_risk(&s.content, choice) {
            Risk::None => None,
            Risk::May => Some(s.say(Stop::MayKill)),
            Risk::Sure => Some(s.say(Stop::Kills)),
        };
        let odds = choice.odds.as_ref().map(|odds| OddsView {
            percent: odds.percent,
            good: rows(s, &odds.good.outcomes, odds.good.then.is_some()),
            bad: rows(s, &odds.bad.outcomes, odds.bad.then.is_some()),
        });
        // With a roll, its sides say where the event goes.
        let goes_on = choice.then.is_some() && odds.is_none();
        let mut sure = rows(s, &choice.outcomes, goes_on);
        // A roll with nothing before it has no sure effect to say.
        if odds.is_some() && choice.outcomes.is_empty() {
            sure.clear();
        }
        ChoiceOption {
            label: s.content.choice_label(s.lang(), event, page, i).to_owned(),
            rows: sure,
            odds,
            kills,
            refused: run.shards_missing(choice).map(|_| {
                s.say(Stop::ShardsMissing {
                    need: choice.price(),
                    have: run.shards,
                })
            }),
        }
    };
    run.event_choices(&s.content)
        .iter()
        .enumerate()
        .map(one)
        .collect()
}
