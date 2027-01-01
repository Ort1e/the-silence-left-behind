//! A run's actions: what changes it, in order. A trail of them, applied again to a new run of the same seed,
//! class and unlocks, gives the same run, without playing its fights (`docs/design/game-design.md`, "Saved progress").

use super::{NodeKind, NodeRef, Run, RunState, Stat};
use crate::card::CardId;
use crate::content::Content;
use crate::game::{Game, Outcome};
use serde::{Deserialize, Serialize};

/// One thing done outside a fight: the `Run` method to call, and with what.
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrailStep {
    Do(Choice),
    /// Back from a card removal to the choices of its rest site or event.
    Back,
    /// How the fight entered ended, and the life left.
    Fought {
        won: bool,
        life: i32,
        /// The power active at the end (`Run::end_fight`); a fight started on it next.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        power: Option<String>,
    },
}

impl TrailStep {
    pub fn fought(outcome: Outcome, life: i32, power: Option<String>) -> TrailStep {
        let won = outcome == Outcome::Won;
        TrailStep::Fought { won, life, power }
    }

    /// Does it to `run`; a fight node gives its fight.
    pub fn apply(&self, c: &Content, run: &mut Run) -> Result<Option<Game>, String> {
        match self {
            TrailStep::Do(choice) => return choice.apply(c, run),
            TrailStep::Back => match run.state {
                RunState::Rest(_) => run.rest_back()?,
                _ => run.event_back()?,
            },
            TrailStep::Fought { won, life, power } => {
                let outcome = if *won { Outcome::Won } else { Outcome::Lost };
                run.end_fight(c, outcome, *life, power.clone())?;
            }
        }
        Ok(None)
    }
}

impl Choice {
    /// Calls its `Run` method; a fight node gives its fight, not played.
    pub fn apply(&self, c: &Content, run: &mut Run) -> Result<Option<Game>, String> {
        match self {
            Choice::Equip(ids) => run.equip(c, ids)?,
            Choice::StartOn(id) => run.start_on(id)?,
            &Choice::Raise(stat) => run.raise(c, stat)?,
            Choice::Branch(id, stat) => run.choose_branch(c, id, *stat)?,
            Choice::Wear(id) => run.wear(c, id)?,
            Choice::TakeOff(id) => run.take_off(c, id)?,
            &Choice::TakeGear(slot) => run.take_gear(c, slot)?,
            Choice::BuyGear => run.buy_gear(c)?,
            Choice::SellGear(id) => run.sell_gear(c, id)?,
            &Choice::Node(node) => match run.map.node(node).ok_or("no such node")?.kind {
                NodeKind::Chest => run.open_chest(c, node)?,
                NodeKind::Rest => run.open_rest(node)?,
                NodeKind::Event => run.open_event(node)?,
                NodeKind::Reminder => run.open_reminder(c, node)?,
                NodeKind::Fight | NodeKind::Elite | NodeKind::Boss => {
                    return run.enter(c, node, true).map(Some);
                }
            },
            Choice::Take(slots) => run.take(c, slots)?,
            Choice::TakeRelic => run.take_chest_relic()?,
            Choice::LeaveChest => run.leave_chest()?,
            &Choice::BuyCard(shelf) => run.buy_card(c, shelf)?,
            Choice::BuyRelic => run.buy_relic()?,
            &Choice::BuyRemoval(id) => run.buy_removal(c, id)?,
            Choice::LeaveReminder => run.leave_reminder()?,
            &Choice::Upgrade(slot) => run.upgrade(c, slot)?,
            Choice::Rest => run.rest(c)?,
            Choice::Prepare => run.prepare(c)?,
            &Choice::RestCard(id) => run.rest_card(c, id)?,
            &Choice::RestSwap(slot) => run.rest_swap(c, slot)?,
            Choice::RestBack => run.rest_back()?,
            Choice::LeaveRest => run.leave_rest()?,
            &Choice::EventChoice(i) => run.choose_event(c, i)?,
            &Choice::EventCard(id) => run.event_card(c, id)?,
            Choice::LeaveEvent => run.leave_event(c)?,
        }
        Ok(None)
    }
}
