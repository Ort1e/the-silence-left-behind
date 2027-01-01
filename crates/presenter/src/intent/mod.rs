//! Clicks instead of menus: an action as what the player points at (a source, a verb, picks).
//! `Selection` narrows the legal actions down to one.

use duel_core::card::Cost;
use duel_core::{CardId, CostPick, Game, PlayerAction, Prompt, Target, Who};

mod go;
mod pile;
mod selection;
pub use go::{ChallengeGo, Go, NavGo, OptionGo, OptionPick, OverGo, Route, RunGo, SetupGo, Watch};
pub use pile::Pile;
pub use selection::Selection;

/// Something the player can click. Cards in piles are told apart by what they are, not by their
/// index: every copy works.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Hand(CardId),
    Graveyard(CardId),
    Banished(CardId),
    Extra(CardId),
    /// A monster zone.
    Monster(Who, usize),
    /// A spell/trap zone.
    SpellTrap(Who, usize),
    /// The field zone.
    Field(Who),
    /// A card as a target or a deck pick, whichever pile it is in (the deck list included).
    Card(CardId),
    /// The current power.
    Power,
    /// A power of the loadout.
    PowerSlot(usize),
    Button(Button),
}

impl Item {
    /// The card it is, for the items that name one.
    pub fn card(self) -> Option<CardId> {
        match self {
            Item::Hand(c)
            | Item::Graveyard(c)
            | Item::Banished(c)
            | Item::Extra(c)
            | Item::Card(c) => Some(c),
            _ => None,
        }
    }

    fn target(t: Option<Target>) -> Vec<Item> {
        t.map(|t| match t {
            Target::OwnMonster(z) => Item::Monster(Who::Player, z),
            Target::EnemyMonster(z) => Item::Monster(Who::Enemy, z),
            Target::EnemySpellTrap(z) => Item::SpellTrap(Who::Enemy, z),
            Target::EnemyField => Item::Field(Who::Enemy),
            Target::Card(c) => Item::Card(c),
        })
        .into_iter()
        .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    EndTurn,
    /// Don't respond.
    Pass,
    /// Don't use the trigger effect.
    Decline,
    /// This option of the enemy effect you choose (`Prompt::Choice`).
    Choice(usize),
    /// No more cards to shuffle back (`Prompt::Recycle`).
    Done,
}

/// What an action does with its source. Two of them on a card become buttons next to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verb {
    Summon,
    /// A normal summon in defense position.
    SummonDefense,
    Activate,
    Set,
    Attack,
    /// Turns the monster to the other battle position.
    Position,
    Discard,
    /// Takes this card from the deck.
    Take,
    /// The next power.
    Choose,
    EndTurn,
    Pass,
    Decline,
    /// Pays a cost with this card, or shuffles it back (`Prompt::Cost`, `Prompt::Recycle`).
    Pick,
    /// Stops picking.
    Done,
}

/// A legal action as the player points at it. `picks`: tributes, materials or the target, in
/// any order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Intent {
    pub source: Item,
    pub verb: Verb,
    pub picks: Vec<Item>,
}

impl Intent {
    /// `a` is one of `g.legal_actions()`.
    pub fn of(g: &Game, a: &PlayerAction) -> Intent {
        let p = &g.player();
        let hand = |i: usize| Item::Hand(p.hand[i]);
        let zone = |z: usize| Item::Monster(Who::Player, z);
        let zones = |list: &[usize]| list.iter().map(|&z| zone(z)).collect();
        let (source, verb, picks) = match a {
            PlayerAction::NormalSummon {
                hand: i,
                tributes,
                defense,
            } => {
                let verb = if *defense && !g.card(p.hand[*i]).defense_position {
                    Verb::SummonDefense
                } else {
                    Verb::Summon
                };
                (hand(*i), verb, zones(tributes))
            }
            PlayerAction::ActivateSpell { hand: i, target } => {
                (hand(*i), Verb::Activate, Item::target(*target))
            }
            PlayerAction::SetCard { hand: i } => (hand(*i), Verb::Set, vec![]),
            PlayerAction::GraveyardEffect { graveyard, choice } => (
                Item::Graveyard(p.graveyard[*graveyard]),
                Verb::Activate,
                Item::target(*choice),
            ),
            PlayerAction::CortegeSummon { extra, materials }
            | PlayerAction::EffigySummon { extra, materials } => (
                Item::Extra(p.vestiges[*extra]),
                Verb::Summon,
                zones(materials),
            ),
            PlayerAction::MonsterEffect { zone: z, choice } => {
                (zone(*z), Verb::Activate, Item::target(*choice))
            }
            PlayerAction::UsePower { choice } => {
                (Item::Power, Verb::Activate, Item::target(*choice))
            }
            PlayerAction::ChoosePower { slot } => (Item::PowerSlot(*slot), Verb::Choose, vec![]),
            PlayerAction::Attack { attacker, target } => (
                zone(*attacker),
                Verb::Attack,
                target
                    .map(|t| Item::Monster(Who::Enemy, t))
                    .into_iter()
                    .collect(),
            ),
            PlayerAction::ChangePosition { zone: z } => (zone(*z), Verb::Position, vec![]),
            PlayerAction::Discard { hand: i } | PlayerAction::DiscardCost { hand: i } => {
                (hand(*i), Verb::Discard, vec![])
            }
            PlayerAction::EndTurn => (Item::Button(Button::EndTurn), Verb::EndTurn, vec![]),
            PlayerAction::ActivateSet { zone: z, choice } => (
                Item::SpellTrap(Who::Player, *z),
                Verb::Activate,
                Item::target(*choice),
            ),
            PlayerAction::Pass => (Item::Button(Button::Pass), Verb::Pass, vec![]),
            PlayerAction::ActivateTrigger { index, target } => {
                (triggering(g, *index), Verb::Activate, Item::target(*target))
            }
            PlayerAction::DeclineTrigger => (Item::Button(Button::Decline), Verb::Decline, vec![]),
            PlayerAction::Pick { card } => (Item::Card(*card), Verb::Take, vec![]),
            PlayerAction::Choose { option } => {
                (Item::Button(Button::Choice(*option)), Verb::Choose, vec![])
            }
            PlayerAction::PayCost { pick } => (paying(g, *pick), Verb::Pick, vec![]),
            PlayerAction::Recycle { card } => (Item::Banished(*card), Verb::Pick, vec![]),
            PlayerAction::StopRecycling => (Item::Button(Button::Done), Verb::Done, vec![]),
            PlayerAction::SummonPosition { defense } => summon_position(g, *defense),
        };
        Intent {
            source,
            verb,
            picks,
        }
    }
}

/// The battle position answer of the open `Prompt::SummonPosition`: the summoned card, summoned or in defense.
fn summon_position(g: &Game, defense: bool) -> (Item, Verb, Vec<Item>) {
    let card = match g.prompt() {
        Some(Prompt::SummonPosition { card, .. }) => *card,
        _ => g.player().hand.first().copied().unwrap_or(0),
    };
    let verb = if defense {
        Verb::SummonDefense
    } else {
        Verb::Summon
    };
    (Item::Card(card), verb, vec![])
}

/// The card of the trigger `index` of the open prompt: legal only while it is open.
fn triggering(g: &Game, index: usize) -> Item {
    let zone = |z: usize| Item::Monster(Who::Player, z);
    let Some(Prompt::Trigger { waiting }) = &g.prompt() else {
        return zone(0);
    };
    // A banished card's (`OnBanished`) is that card.
    let w = &waiting[index];
    match w.zone {
        None => Item::Banished(w.card),
        Some(z) => zone(z),
    }
}

/// What `pick` of the open cost prompt points at.
fn paying(g: &Game, pick: CostPick) -> Item {
    match (pick, &g.prompt()) {
        (CostPick::Zone(z), _) => Item::Monster(Who::Player, z),
        (CostPick::Card(c), Some(Prompt::Cost { cost, .. })) => match cost {
            Cost::Banish { .. } => Item::Graveyard(c),
            _ => Item::Banished(c),
        },
        (CostPick::Card(c), _) => Item::Card(c),
    }
}

#[cfg(test)]
pub(crate) mod tests;
