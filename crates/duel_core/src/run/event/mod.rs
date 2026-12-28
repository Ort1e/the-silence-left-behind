//! Event nodes (docs/design/biome-deep-forest.md, "Events"): no fight, no card reward, a choice on each page.

mod outcome;

pub use outcome::Risk;

pub use crate::content::Gain;

use super::{NodeKind, NodeRef, Run, RunState};
use crate::card::CardId;
use crate::content::{Content, EventChoice, EventDef};

/// The event being played.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventState {
    /// `Content::event`.
    pub event: String,
    /// The page shown; `None`: the first one.
    pub page: Option<String>,
    pub step: EventStep,
    /// What it gave so far, on every page.
    pub gains: Vec<Gain>,
    /// Each roll made so far, on every page: true if its good side came up.
    pub rolls: Vec<bool>,
    /// The page to open once the choice taken is answered.
    next: Option<String>,
    /// The choice taken gave or rolled something: it can't be taken back.
    settled: bool,
}

impl EventState {
    /// The event `id`, on its first page.
    pub fn open(id: &str) -> EventState {
        EventState::at_step(id, EventStep::Choose)
    }

    /// The first page of the event `id`, at `step`.
    pub fn at_step(id: &str, step: EventStep) -> EventState {
        EventState {
            event: id.to_owned(),
            page: None,
            step,
            gains: Vec::new(),
            rolls: Vec::new(),
            next: None,
            settled: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventStep {
    /// Pick a choice: `Run::choose_event`.
    Choose,
    /// Pick a card of the deck to remove (`Run::removable`): `Run::event_card`, or `Run::event_back`.
    Remove,
    /// Pick one of these staples: `Run::event_card`.
    Staple(Vec<CardId>),
    /// Pick a card of the deck to swap (`Run::swappable`): `Run::event_card`, or `Run::event_back`.
    Swap,
    /// The cards offered in place of `out`: `Run::event_card` takes one, or `Run::event_back`.
    SwapOffer { out: CardId, cards: Vec<CardId> },
    /// Pick one of these Rare cards: `Run::event_card`.
    Rare(Vec<CardId>),
    /// Pick a card of the deck to copy (`Run::copyable`): `Run::event_card`, or `Run::event_back`.
    Copy,
    /// Over: `Run::leave_event`.
    Done,
}

impl Run {
    /// Goes to the event `node`. Then `choose_event`.
    pub fn open_event(&mut self, node: NodeRef) -> Result<(), String> {
        if !self.choices().contains(&node) {
            return Err(format!("node {node:?} can't be reached from here"));
        }
        let event = match self.map.node(node) {
            Some(n) if n.kind == NodeKind::Event => n.event.clone(),
            _ => return Err(format!("node {node:?} isn't an event")),
        };
        self.scope(node);
        self.go_to(node);
        self.state = RunState::Event(EventState::open(&event));
        Ok(())
    }

    /// The event being played, as defined in `data/events.ron`.
    pub fn event<'a>(&self, c: &'a Content) -> Option<&'a EventDef> {
        self.event_state().ok().and_then(|e| c.event(&e.event))
    }

    /// The choices of the page shown.
    pub fn event_choices<'a>(&self, c: &'a Content) -> &'a [EventChoice] {
        let Ok(e) = self.event_state() else {
            return &[];
        };
        c.event(&e.event)
            .map_or(&[], |def| def.choices_on(e.page.as_deref()))
    }

    /// The memory shards missing to take this choice (`None`: it can be taken).
    pub fn shards_missing(&self, choice: &EventChoice) -> Option<u32> {
        let missing = choice.price().saturating_sub(self.shards);
        (missing > 0).then_some(missing)
    }

    /// The choices of the page shown that can be paid and can't lose the run.
    pub fn safe_event_choices(&self, c: &Content) -> Vec<usize> {
        let choices = self.event_choices(c).iter().enumerate();
        choices
            .filter(|(_, x)| {
                self.shards_missing(x).is_none() && self.choice_risk(c, x) == Risk::None
            })
            .map(|(i, _)| i)
            .collect()
    }

    /// Takes the choice `i` of the page. A card question may follow, another page, or the end of the run.
    pub fn choose_event(&mut self, c: &Content, i: usize) -> Result<(), String> {
        if self.event_state()?.step != EventStep::Choose {
            return Err("the choice is made already".to_owned());
        }
        let choice = self.event_choices(c).get(i);
        let choice = choice.ok_or(format!("no choice {i}"))?;
        if let Some(n) = self.shards_missing(choice) {
            return Err(format!("{n} memory shards missing"));
        }
        let e = self.event_state_mut()?;
        e.next.clone_from(&choice.then);
        e.settled = false;
        self.apply_outcomes(c, &choice.outcomes)?;
        if self.state == RunState::Lost {
            return Ok(());
        }
        if let Some(odds) = &choice.odds {
            let good = self.rng.below(100) < usize::from(odds.percent);
            let branch = if good { &odds.good } else { &odds.bad };
            let e = self.event_state_mut()?;
            e.settled = true;
            e.rolls.push(good);
            e.next.clone_from(&branch.then);
            self.apply_outcomes(c, &branch.outcomes)?;
            if self.state == RunState::Lost {
                return Ok(());
            }
        }
        if self.event_state()?.step == EventStep::Choose {
            self.turn_page(c)?;
        }
        Ok(())
    }

    /// The choice taken is answered: on to the page it opens. An ending, or no page: the event is over.
    fn turn_page(&mut self, c: &Content) -> Result<(), String> {
        let e = self.event_state_mut()?;
        let next = e.next.take();
        let goes_on = next.is_some();
        if goes_on {
            e.page = next;
        }
        e.settled = false;
        let step = match goes_on && !self.event_choices(c).is_empty() {
            true => EventStep::Choose,
            false => EventStep::Done,
        };
        self.event_state_mut()?.step = step;
        Ok(())
    }

    /// Answers the card question: the card to remove, to swap, or to take.
    pub fn event_card(&mut self, c: &Content, card: CardId) -> Result<(), String> {
        let gain = match self.event_state()?.step.clone() {
            EventStep::Remove => {
                self.remove_card(c, card)?;
                Gain::Removed(card)
            }
            EventStep::Staple(offer) | EventStep::Rare(offer) if offer.contains(&card) => {
                for _ in 1..self.gain_card(c, card) {
                    self.event_state_mut()?.gains.push(Gain::Card(card));
                }
                Gain::Card(card)
            }
            EventStep::Copy if self.copyable(c).contains(&card) => {
                for _ in 1..self.gain_card(c, card) {
                    self.event_state_mut()?.gains.push(Gain::Card(card));
                }
                Gain::Card(card)
            }
            EventStep::Swap if self.swappable(c).contains(&card) => {
                let cards = self.swap_offer(c, card);
                self.event_state_mut()?.step = EventStep::SwapOffer { out: card, cards };
                return Ok(());
            }
            EventStep::SwapOffer { out, cards } if cards.contains(&card) => {
                self.remove_card(c, out)?;
                self.cards.push(c.cards.get(card).id.clone());
                Gain::Swapped {
                    from: out,
                    to: card,
                }
            }
            _ => return Err(format!("card {card} can't be picked")),
        };
        self.event_state_mut()?.gains.push(gain);
        self.turn_page(c)
    }

    /// True if a card removal, copy or swap can still be backed out of: to the choices if the choice gave and rolled nothing, from the
    /// swap's offer to the deck.
    pub fn event_can_go_back(&self) -> bool {
        self.event_state().is_ok_and(|e| match e.step {
            EventStep::Remove | EventStep::Swap | EventStep::Copy => !e.settled,
            EventStep::SwapOffer { .. } => true,
            _ => false,
        })
    }

    /// Back from the card removal or swap to the choices, or from the swap's offer to the deck.
    pub(crate) fn event_back(&mut self) -> Result<(), String> {
        if !self.event_can_go_back() {
            return Err("the event can't be taken back".to_owned());
        }
        let e = self.event_state_mut()?;
        e.step = match e.step {
            EventStep::SwapOffer { .. } => EventStep::Swap,
            _ => EventStep::Choose,
        };
        Ok(())
    }

    /// Closes the event screen: back to the map, or to the card reward it gave (`Run::take`).
    pub fn leave_event(&mut self, c: &Content) -> Result<(), String> {
        let e = self.event_state()?;
        if e.step != EventStep::Done {
            return Err("the event isn't over".to_owned());
        }
        self.state = if e.gains.contains(&Gain::CardReward) {
            self.reward_state(c)?
        } else {
            RunState::Map
        };
        Ok(())
    }

    fn event_state(&self) -> Result<&EventState, String> {
        match &self.state {
            RunState::Event(e) => Ok(e),
            _ => Err("no event open".to_owned()),
        }
    }

    fn event_state_mut(&mut self) -> Result<&mut EventState, String> {
        match &mut self.state {
            RunState::Event(e) => Ok(e),
            _ => Err("no event open".to_owned()),
        }
    }
}
