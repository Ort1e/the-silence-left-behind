//! The decisions the player makes while effects resolve: what an open prompt asks.

use crate::card::{Action, CardId, Cost, Filter, Trigger};
use crate::game::{Assault, Pile, PlayerAction, Resolution, Target};

/// A decision the player makes before anything else goes on.
/// While one is open, `legal_actions()` lists only its answers.
#[derive(Debug, Clone)]
pub enum Prompt {
    /// Your trigger effects waiting to go on the chain ("you can"): which one is next, or none of them.
    /// While a `mandatory` one is left there is no "don't".
    Trigger { waiting: Vec<Waiting> },
    /// An effect is resolving and takes a card from the deck: pick which one.
    /// `resolution`: the effect (its card is `None` for a power), with its actions still to resolve.
    Pick {
        action: Action,
        resolution: Resolution,
        options: Vec<CardId>,
    },
    /// You activated an effect whose cost discards from the hand: pick the card (`count` left).
    /// `options`: hand indices, one per distinct card. The effect resolves once all are paid.
    DiscardCost {
        card: CardId,
        trigger: Trigger,
        zone: Option<usize>,
        target: Option<Target>,
        count: u8,
        filter: Filter,
        options: Vec<usize>,
    },
    /// The enemy's effect lets you choose what it does (`Action::OpponentChooses`). Each option
    /// is an enemy action, with the card it takes already picked (`None`: it takes none), so
    /// the question can name it. `resolution`: the enemy's effect, with its actions still to resolve after it.
    Choice {
        options: Vec<(Action, Option<CardId>)>,
        resolution: Resolution,
    },
    /// Your `action` has a cost you choose how to pay (banish, shuffle back, tribute, banish from the field):
    /// pick the cards one at a time, before it is activated (`effects/cost_pick.rs`). `picked`: so far.
    /// `before`: the prompt that `action` answers (a trigger), back when it is activated.
    Cost {
        card: CardId,
        cost: Cost,
        action: Box<PlayerAction>,
        before: Option<Box<Prompt>>,
        picked: Vec<CostPick>,
        options: Vec<CostPick>,
    },
    /// Your effect shuffles up to `action`'s max of these banished cards into the deck: pick them one at a
    /// time, or stop (Reprise). `picked`: so far. `resolution`: the effect, with its actions after it.
    Recycle {
        action: Action,
        picked: Vec<CardId>,
        resolution: Resolution,
        options: Vec<CardId>,
    },
    /// A declared attack's attacker or target changed while it waited for its answers: the attack is
    /// declared again, at a new target or directly (`Pass`: not at all — the monster has then spent
    /// its attack this turn).
    Redeclare { attack: Assault },
    /// Your special summon resolves: the monster's battle position, attack or defense. The card waits
    /// in its pile (`pile`, `index`) until the position is answered. `resolution`: the effect, with its
    /// actions after the summon.
    SummonPosition {
        card: CardId,
        pile: Pile,
        index: usize,
        resolution: Resolution,
    },
}

/// A trigger effect of yours that can go on the chain now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    pub card: CardId,
    pub trigger: Trigger,
    /// `None`: it is banished (`OnBanished`).
    pub zone: Option<usize>,
    /// What it can target (`[None]` if it targets nothing).
    pub options: Vec<Option<Target>>,
    pub mandatory: bool,
}

/// One card of a cost you pay (`Prompt::Cost`): a card of the graveyard or of the banished pile, or the
/// monster in one of your zones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CostPick {
    Card(CardId),
    Zone(usize),
}
