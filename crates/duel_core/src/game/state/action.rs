//! What the player may do in a fight: the actions `legal_actions()` lists and `apply()` takes.

use crate::card::{CardId, Trigger};
use crate::game::{CostPick, Target, Who};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayerAction {
    /// `tributes` are the monster zones sent to the graveyard first (high-level monsters).
    /// The summoned monster's on-summon effect is asked for afterwards (`Prompt::Trigger`).
    /// `defense`: face-up in defense position (a card summoned in defense by its own text has only this one).
    NormalSummon {
        hand: usize,
        tributes: Vec<usize>,
        defense: bool,
    },
    /// `target`: what a targeted spell picks (Regalia Clash).
    ActivateSpell {
        hand: usize,
        target: Option<Target>,
    },
    SetCard {
        hand: usize,
    },
    /// `choice`: what it targets (a graveyard card, an enemy card); `None` when it targets
    /// nothing or picks from the deck (at resolution).
    GraveyardEffect {
        graveyard: usize,
        choice: Option<Target>,
    },
    CortegeSummon {
        extra: usize,
        materials: Vec<usize>,
    },
    /// `materials`: the monster zones placed under the Effigy monster.
    EffigySummon {
        extra: usize,
        materials: Vec<usize>,
    },
    /// The ignition or quick effect of your monster in this zone (quick ones also in windows).
    MonsterEffect {
        zone: usize,
        choice: Option<Target>,
    },
    /// Use the current archetype power (costs energy).
    UsePower {
        choice: Option<Target>,
    },
    /// After using a power: pick the next one from the loadout.
    ChoosePower {
        slot: usize,
    },
    Attack {
        attacker: usize,
        target: Option<usize>,
    },
    /// Turn your monster in this zone to the other battle position (once per monster per turn, before battle).
    ChangePosition {
        zone: usize,
    },
    Discard {
        hand: usize,
    },
    EndTurn,
    /// In a response window: activate the set trap in this spell/trap zone, or in your main phase too the quick-play
    /// spell set there (never the turn it was set), aimed at `choice` if its effect picks a
    /// card (Curtain Call destroys the enemy card chosen).
    ActivateSet {
        zone: usize,
        choice: Option<Target>,
    },
    /// In a response window: let the attack or the effect go on.
    Pass,
    /// `Prompt::Trigger`: use your monster's trigger effect (`target`: what it targets).
    ActivateTrigger {
        /// Which of the prompt's waiting triggers.
        index: usize,
        target: Option<Target>,
    },
    /// `Prompt::Trigger`: don't use it.
    DeclineTrigger,
    /// `Prompt::Pick`: the deck card the resolving effect takes.
    Pick {
        card: CardId,
    },
    /// `Prompt::DiscardCost`: the hand card discarded to pay the effect's cost.
    DiscardCost {
        hand: usize,
    },
    /// `Prompt::Choice`: the option of the enemy's effect you take (index in `options`).
    Choose {
        option: usize,
    },
    /// `Prompt::Cost`: one card that pays the cost.
    PayCost {
        pick: CostPick,
    },
    /// `Prompt::Recycle`: one more banished card to shuffle into the deck.
    Recycle {
        card: CardId,
    },
    /// `Prompt::Recycle`: shuffle the ones picked, no more.
    StopRecycling,
    /// `Prompt::SummonPosition`: the battle position of the special summoned monster.
    SummonPosition {
        defense: bool,
    },
}

/// A trigger of `who` waiting for the chain to end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Pending {
    pub who: Who,
    pub card: CardId,
    pub trigger: Trigger,
    /// `None`: it isn't on the field (banished, milled), or it is a spell.
    pub zone: Option<usize>,
}
