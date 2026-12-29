//! Mirror Bot's decisions, one at a time: the choice for where a run stands, and the move for where a fight stands.
//! `Job` applies them to its own run; a front end applies the same ones to show the bot playing.

use crate::bot::{LONGEST, Limits, MAX_STEPS, Pilot, Planner};
use crate::card::CardId;
use crate::content::Content;
use crate::game::{Game, Outcome};
use crate::record::Move;
use crate::rng::mix;
use crate::run::Stat;
use crate::run::matchup;
use crate::run::sensible::{Chooser, GearChange, Purchase};
use crate::run::{EventStep, NodeRef, RestStep, Run, RunState};
use serde::{Deserialize, Serialize};

/// One thing the bot does outside a fight: the `Run` method to call, and with what.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Choice {
    Equip(Vec<String>),
    /// The power the next fights start on. The player's only: Mirror Bot keeps the default.
    StartOn(String),
    /// A stat point placed.
    Raise(Stat),
    /// The branch of a power chosen (`Run::choose_branch`).
    Branch(String, Option<Stat>),
    /// Goes to this node of the map.
    Node(NodeRef),
    /// The reward slots to take.
    Take(Vec<usize>),
    /// Keeps the relic the open chest offers.
    TakeRelic,
    /// Refuses the chest's relic (none was offered).
    LeaveChest,
    /// Buys the card on this shelf of the Reminder.
    BuyCard(usize),
    BuyRelic,
    BuyGear,
    /// Sells this piece of the bag at the Reminder. The player's only: Mirror Bot keeps its pieces.
    SellGear(String),
    /// Wears this piece of the bag.
    Wear(String),
    /// Puts this worn piece in the bag.
    TakeOff(String),
    /// The slot of the boss's pieces to take, or none.
    TakeGear(Option<usize>),
    /// Pays the Reminder to remove this card.
    BuyRemoval(CardId),
    LeaveReminder,
    Upgrade(usize),
    Rest,
    Prepare,
    RestCard(CardId),
    /// The offered card in this slot, for the one picked.
    RestSwap(usize),
    /// Back from the swap, to rest instead.
    RestBack,
    LeaveRest,
    EventChoice(usize),
    EventCard(CardId),
    LeaveEvent,
}

/// What Mirror Bot remembers from one choice to the next.
pub struct Brain {
    limits: Limits,
    /// Powers owned when they were last equipped.
    owned: usize,
    /// Choices made so far.
    choices: usize,
    /// The rest site's offer held nothing better: it rests.
    swap_refused: bool,
    /// Card rewards offered so far: the stage the matchup table is read at.
    rounds: usize,
}

impl Brain {
    /// `run` is new, on the map.
    pub fn new(run: &Run, limits: Limits) -> Brain {
        Brain {
            limits,
            owned: run.powers.len(),
            choices: 0,
            swap_refused: false,
            rounds: 0,
        }
    }

    /// What the bot does where `run` stands: on the map or at one of its stops, not in a fight nor over.
    pub fn choose(&mut self, c: &Content, run: &Run) -> Result<Choice, String> {
        self.choices += 1;
        if self.choices > LONGEST {
            return Err("the run never ends".to_owned());
        }
        let chooser = Chooser {
            scores: c
                .mirror_scores
                .get(&run.archetype)
                .map_or(&[], Vec::as_slice),
        };
        Ok(match &run.state {
            RunState::Map if !run.gear.offer.is_empty() => {
                Choice::TakeGear(chooser.gear(c, run, &run.gear.offer))
            }
            RunState::Map => {
                if let Some(stat) = chooser.raise(c, run) {
                    Choice::Raise(stat)
                } else if let Some(change) = chooser.dress(c, run) {
                    match change {
                        GearChange::Wear(id) => Choice::Wear(id),
                        GearChange::TakeOff(id) => Choice::TakeOff(id),
                    }
                } else if let Some((id, stat)) = chooser.branch(c, run) {
                    Choice::Branch(id, Some(stat))
                } else if run.powers.len() != self.owned {
                    self.owned = run.powers.len();
                    Choice::Equip(chooser.equip(&run.powers, c.rules.energy.loadout))
                } else {
                    let choices = run.choices();
                    if choices.is_empty() {
                        return Err("no node to go to".to_owned());
                    }
                    Choice::Node(self.node(c, run, &chooser, &choices))
                }
            }
            RunState::Reward(offer) => {
                self.rounds += 1;
                Choice::Take(chooser.reward(c, run, offer))
            }
            RunState::Chest(Some(_)) => Choice::TakeRelic,
            RunState::Chest(None) => Choice::LeaveChest,
            RunState::Shop(stock) => match chooser.purchase(c, run, stock) {
                Some(Purchase::Card(shelf)) => Choice::BuyCard(shelf),
                Some(Purchase::Relic) => Choice::BuyRelic,
                Some(Purchase::Gear) => Choice::BuyGear,
                Some(Purchase::Removal(card)) => Choice::BuyRemoval(card),
                None => Choice::LeaveReminder,
            },
            RunState::Gear(offer) => Choice::TakeGear(chooser.gear(c, run, offer)),
            RunState::Upgrade(offer) => Choice::Upgrade(chooser.best(offer)),
            RunState::Rest(step) => self.at_rest(c, run, &chooser, step),
            RunState::Event(e) => self.at_event(c, run, &chooser, &e.step)?,
            s @ (RunState::Won | RunState::Lost | RunState::Fight) => {
                return Err(format!("left in {s:?}"));
            }
        })
    }

    fn at_rest(&mut self, c: &Content, run: &Run, chooser: &Chooser, step: &RestStep) -> Choice {
        match step {
            RestStep::Choose => {
                let wanted = chooser.swap_wanted(c, run);
                if self.swap_refused || chooser.rest(c, run, wanted.is_some()) {
                    Choice::Rest
                } else {
                    Choice::Prepare
                }
            }
            RestStep::Swap if self.swap_refused => Choice::RestBack,
            RestStep::Swap => match chooser.swap_wanted(c, run) {
                Some(card) => Choice::RestCard(card),
                None => Choice::RestBack,
            },
            RestStep::Offer { out, cards } => match chooser.swap_slot(*out, cards) {
                Some(slot) => Choice::RestSwap(slot),
                None => {
                    self.swap_refused = true;
                    Choice::RestBack
                }
            },
            RestStep::Done(_) => {
                self.swap_refused = false;
                Choice::LeaveRest
            }
        }
    }

    fn at_event(
        &self,
        c: &Content,
        run: &Run,
        chooser: &Chooser,
        step: &EventStep,
    ) -> Result<Choice, String> {
        Ok(match step {
            EventStep::Choose => {
                let choice = chooser
                    .event_choice(c, run, &run.safe_event_choices(c))
                    .ok_or("an event where every choice ends the run")?;
                Choice::EventChoice(choice)
            }
            EventStep::Remove => {
                let cards = run.removable(c);
                match cards.is_empty() {
                    true => Choice::LeaveEvent,
                    false => Choice::EventCard(
                        chooser
                            .removal(c, &cards)
                            .unwrap_or_else(|| cards[chooser.worst(&cards)]),
                    ),
                }
            }
            EventStep::Copy => {
                let cards = run.copyable(c);
                Choice::EventCard(cards[chooser.best(&cards)])
            }
            // Taken back, the swap would be chosen again: the worst card goes if none is worth it.
            EventStep::Swap => {
                let cards = run.swappable(c);
                match chooser.swap_wanted(c, run) {
                    Some(card) => Choice::EventCard(card),
                    None if cards.is_empty() => Choice::LeaveEvent,
                    None => Choice::EventCard(cards[chooser.worst(&cards)]),
                }
            }
            EventStep::Staple(offer)
            | EventStep::Rare(offer)
            | EventStep::SwapOffer { cards: offer, .. }
                if !offer.is_empty() =>
            {
                Choice::EventCard(offer[chooser.best(offer)])
            }
            EventStep::Staple(_)
            | EventStep::Rare(_)
            | EventStep::SwapOffer { .. }
            | EventStep::Done => Choice::LeaveEvent,
        })
    }

    /// The next node: by the matchup rule when the Doctrine has a table, else the sensible rank.
    fn node(&self, c: &Content, run: &Run, chooser: &Chooser, choices: &[NodeRef]) -> NodeRef {
        let Some(table) = c.matchups.get(&run.archetype) else {
            return chooser.node(c, run, choices);
        };
        let picks: Vec<matchup::Choice> = choices
            .iter()
            .map(|&n| matchup::Choice {
                rank: Chooser::rank(c, run, n),
                win: run
                    .map
                    .node(n)
                    .and_then(|x| matchup::at(table.get(&x.enemy)?, self.rounds)),
            })
            .collect();
        choices[matchup::pick(&picks)]
    }

    /// The bot of the fight at `node`: ask before the run enters it.
    pub fn fight(&self, run: &Run, node: NodeRef) -> FightBrain {
        let seed = mix(run.seed ^ mix(run.run_floor(node.0) as u64 + 1));
        FightBrain {
            pilot: Planner::with_limits(seed, self.limits),
            actions: 0,
        }
    }
}

/// Mirror Bot in one fight.
pub struct FightBrain {
    pilot: Planner,
    /// Bot actions taken.
    actions: usize,
}

impl FightBrain {
    /// The next move of the fight `g`; `None` once it is over (`end`).
    pub fn next(&mut self, g: &Game) -> Option<Move> {
        if self.end(g).is_some() {
            return None;
        }
        if g.busy() {
            return Some(Move::Step);
        }
        let actions = g.legal_actions();
        let chosen = self.pilot.choose(g, &actions);
        self.actions += 1;
        let at = actions.iter().position(|a| *a == chosen);
        Some(Move::Act(at.expect("a pilot chooses a legal action")))
    }

    /// How the fight ended, and the life left (a timeout is lost).
    pub fn end(&self, g: &Game) -> Option<(Outcome, i32)> {
        let over = g.outcome.is_some() || self.actions >= MAX_STEPS;
        over.then(|| {
            (
                g.outcome.unwrap_or(Outcome::Lost),
                g.board.player.life_points,
            )
        })
    }
}
