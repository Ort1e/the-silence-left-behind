//! The run in progress and the choices on its screens, and the challenge it races against.

use super::ChallengeOver;
use duel_core::mirror::{Choice, TrailStep};
use duel_core::run::challenge::Challenge;
use duel_core::run::{EventStep, NodeRef, RestStep, Run, RunState, Unlock};
use duel_core::{CardId, Content};

#[derive(Default)]
pub struct RunFlow {
    /// The run in progress; `None` for a single fight from the setup screen.
    run: Option<Run>,
    /// Reward and upgrade screens: the offer slots picked so far.
    picked: Vec<usize>,
    /// Event and rest screens: the card picked to be removed or taken.
    card_pick: Option<CardId>,
    /// Reminder screen: the deck is shown, to pick the card to remove.
    removing: bool,
    /// Reminder: the bag is shown, to sell a piece.
    selling: bool,
    /// End of a won run: the cards whose flavor text it revealed.
    revealed: Vec<CardId>,
    /// End of a won run: what it unlocked for good.
    unlocked: Vec<Unlock>,
    /// What `run` races against, until it is recorded.
    challenge: Option<Challenge>,
    /// The record opened on the comparison.
    challenge_over: Option<ChallengeOver>,
    /// What the player did in `run`, for its record.
    trail: Vec<TrailStep>,
}

impl RunFlow {
    pub fn run(&self) -> Option<&Run> {
        self.run.as_ref()
    }

    pub fn picked(&self) -> &[usize] {
        &self.picked
    }

    pub fn card_pick(&self) -> Option<CardId> {
        self.card_pick
    }

    pub fn removing(&self) -> bool {
        self.removing
    }

    pub(super) fn set_removing(&mut self, removing: bool) {
        self.removing = removing;
    }

    pub fn revealed(&self) -> &[CardId] {
        &self.revealed
    }

    pub fn unlocked(&self) -> &[Unlock] {
        &self.unlocked
    }

    pub fn challenge_over(&self) -> Option<&ChallengeOver> {
        self.challenge_over.as_ref()
    }

    /// Does the run played now go in the records?
    pub fn in_challenge(&self) -> bool {
        self.challenge.is_some()
    }

    /// Where the event is, if one is open.
    pub fn event_step(&self) -> Option<&EventStep> {
        match self.run.as_ref().map(|r| &r.state) {
            Some(RunState::Event(e)) => Some(&e.step),
            _ => None,
        }
    }

    /// Where the rest site is, if one is open.
    pub fn rest_step(&self) -> Option<&RestStep> {
        match self.run.as_ref().map(|r| &r.state) {
            Some(RunState::Rest(step)) => Some(step),
            _ => None,
        }
    }

    /// Event and rest screens: is there a way back from the card removal?
    pub fn card_can_go_back(&self) -> bool {
        matches!(
            self.rest_step(),
            Some(RestStep::Swap | RestStep::Offer { .. })
        ) || self.removing
            || self.selling
            || self.run.as_ref().is_some_and(Run::event_can_go_back)
    }

    /// Upgrade screen: picks this slot of the offer, instead of the other one.
    pub fn pick_upgrade(&mut self, slot: usize) {
        self.picked = vec![slot];
    }

    /// The run in progress, to move it on.
    pub(super) fn run_in_progress(&mut self) -> Option<&mut Run> {
        self.run.as_mut()
    }

    /// A new run, nothing of it done yet.
    pub(super) fn begin(&mut self, run: Run, race: Challenge) {
        self.run = Some(run);
        self.challenge = Some(race);
        self.challenge_over = None;
        self.trail.clear();
        self.picked.clear();
    }

    /// The saved run, and what was done in it.
    pub(super) fn resume(&mut self, run: Run, race: Option<Challenge>, trail: Vec<TrailStep>) {
        self.run = Some(run);
        self.challenge = race;
        self.trail = trail;
        self.challenge_over = None;
        self.forget_picks();
    }

    /// Back to the menu: nothing of the run stays.
    pub(super) fn leave(&mut self) {
        *self = RunFlow {
            trail: std::mem::take(&mut self.trail),
            ..RunFlow::default()
        };
    }

    /// Puts `run` in the place of the one in progress, which is returned.
    pub(super) fn replace_run(&mut self, run: Option<Run>) -> Option<Run> {
        std::mem::replace(&mut self.run, run)
    }

    /// No offer slot picked.
    pub(super) fn clear_picked(&mut self) {
        self.picked.clear();
    }

    pub(super) fn clear_card_pick(&mut self) {
        self.card_pick = None;
    }

    pub(super) fn set_card_pick(&mut self, card: Option<CardId>) {
        self.card_pick = card;
    }

    /// Nothing picked on any screen.
    pub(super) fn forget_picks(&mut self) {
        self.picked.clear();
        self.card_pick = None;
        self.removing = false;
        self.selling = false;
    }

    pub fn selling(&self) -> bool {
        self.selling
    }

    /// Shows the bag or the shelves, nothing picked.
    pub(super) fn set_selling(&mut self, selling: bool) {
        self.forget_picks();
        self.selling = selling;
    }

    /// Picks or unpicks an offer slot, `max` at most.
    pub(super) fn toggle_picked(&mut self, slot: usize, max: usize) {
        if let Some(i) = self.picked.iter().position(|&s| s == slot) {
            self.picked.remove(i);
        } else if self.picked.len() < max {
            self.picked.push(slot);
        }
    }

    /// Takes the cards picked of the reward: the slots taken. `None` without a run.
    pub(super) fn take_reward(&mut self, c: &Content) -> Option<Result<Vec<usize>, String>> {
        let run = self.run.as_mut()?;
        Some(
            run.take(c, &self.picked)
                .map(|()| std::mem::take(&mut self.picked)),
        )
    }

    /// Takes the upgrade picked: its slot. `None` without a run or a pick.
    pub(super) fn take_upgrade(&mut self, c: &Content) -> Option<Result<usize, String>> {
        let run = self.run.as_mut()?;
        let &slot = self.picked.first()?;
        Some(run.upgrade(c, slot).map(|()| {
            self.picked.clear();
            slot
        }))
    }

    /// Removes or takes the picked card: the choice made. `None` if there is nothing to take.
    pub(super) fn take_card(&mut self, c: &Content) -> Option<Result<Choice, String>> {
        let card = self.card_pick.take();
        let (run, card) = (self.run.as_mut()?, card?);
        let choice = match &run.state {
            RunState::Shop(_) => Choice::BuyRemoval(card),
            RunState::Rest(RestStep::Offer { cards, .. }) => {
                Choice::RestSwap(cards.iter().position(|&x| x == card)?)
            }
            RunState::Rest(_) => Choice::RestCard(card),
            _ => Choice::EventCard(card),
        };
        self.removing = false;
        Some(choice.apply(c, run).map(|_| choice))
    }

    /// Marks a pick on its screen: is there something to see before it is made?
    pub(super) fn highlight(&mut self, choice: &Choice) -> bool {
        match choice {
            Choice::Take(slots) => self.picked = slots.clone(),
            Choice::Upgrade(slot) => self.picked = vec![*slot],
            Choice::TakeGear(slot) => self.picked = slot.iter().copied().collect(),
            Choice::BuyCard(slot) => self.picked = vec![*slot],
            // The relic's shelf follows the cards'.
            Choice::BuyRelic => {
                let Some(RunState::Shop(stock)) = self.run.as_ref().map(|r| &r.state) else {
                    return false;
                };
                self.picked = vec![stock.cards.len()];
            }
            // The piece's shelf follows the relic's.
            Choice::BuyGear => {
                let Some(RunState::Shop(stock)) = self.run.as_ref().map(|r| &r.state) else {
                    return false;
                };
                self.picked = vec![stock.cards.len() + usize::from(stock.relic.is_some())];
            }
            // The deck opens with the card picked, as when you pay for a removal.
            Choice::BuyRemoval(id) => {
                self.removing = true;
                self.card_pick = Some(*id);
            }
            Choice::RestCard(id) | Choice::EventCard(id) => self.card_pick = Some(*id),
            Choice::RestSwap(slot) => {
                let Some(RestStep::Offer { cards, .. }) = self.rest_step() else {
                    return false;
                };
                self.card_pick = cards.get(*slot).copied();
            }
            _ => return false,
        }
        true
    }

    pub(super) fn challenge(&self) -> Option<&Challenge> {
        self.challenge.as_ref()
    }

    pub(super) fn challenge_mut(&mut self) -> Option<&mut Challenge> {
        self.challenge.as_mut()
    }

    /// The race is over, with what was done in it: recorded once.
    pub(super) fn take_race(&mut self) -> Option<(Challenge, Vec<TrailStep>)> {
        let challenge = self.challenge.take()?;
        Some((challenge, std::mem::take(&mut self.trail)))
    }

    pub(super) fn trail(&self) -> &[TrailStep] {
        &self.trail
    }

    /// Adds a step to the trail, while the run is raced.
    pub(super) fn add_step(&mut self, step: TrailStep) {
        if self.challenge.is_some() {
            self.trail.push(step);
        }
    }

    /// Takes back the way to `node`, if it is the last step.
    pub(super) fn untrace_node(&mut self, node: NodeRef) {
        if self.trail.last() == Some(&TrailStep::Do(Choice::Node(node))) {
            self.trail.pop();
        }
    }

    pub(super) fn open_record(&mut self, over: ChallengeOver) {
        self.challenge_over = Some(over);
    }

    pub(super) fn close_record(&mut self) {
        self.challenge_over = None;
    }

    /// What the run that just ended revealed and unlocked.
    pub(super) fn set_prizes(&mut self, revealed: Vec<CardId>, unlocked: Vec<Unlock>) {
        self.revealed = revealed;
        self.unlocked = unlocked;
    }
}

/// Sets a run up as a test needs it.
#[cfg(any(test, feature = "test-support"))]
impl RunFlow {
    pub fn challenge_over_mut(&mut self) -> Option<&mut ChallengeOver> {
        self.challenge_over.as_mut()
    }

    pub fn set_picked(&mut self, picked: Vec<usize>) {
        self.picked = picked;
    }

    pub fn run_mut(&mut self) -> Option<&mut Run> {
        self.run.as_mut()
    }

    pub fn set_run(&mut self, run: Option<Run>) {
        self.run = run;
    }

    pub fn set_unlocked(&mut self, unlocked: Vec<Unlock>) {
        self.unlocked = unlocked;
    }

    pub fn set_revealed(&mut self, cards: Vec<CardId>) {
        self.revealed = cards;
    }
}
