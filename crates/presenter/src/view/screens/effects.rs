//! What an event does or gave, one row per effect: an icon and words in a role color.

use super::cards::CardAbout;
use crate::{Icon, Session};
use duel_core::CardId;
use duel_core::content::{EventOutcome, Gain};
use duel_core::describe::{gain_text, goes_on_text, outcome_text};

/// What a row is to the player. In the order rows are shown: costs first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EffectRole {
    Cost,
    Curse,
    Gain,
    /// Nothing happens.
    Neutral,
    /// The event goes on: what comes is unknown.
    GoesOn,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EffectRow {
    pub role: EffectRole,
    pub icon: Icon,
    pub text: String,
    /// The card it names, to be read whole.
    pub card: Option<EffectCard>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EffectCard {
    pub id: CardId,
    pub about: CardAbout,
}

fn named(s: &Session, id: CardId) -> EffectCard {
    EffectCard {
        id,
        about: CardAbout::of(s, id),
    }
}

/// The rows of a choice, or of one side of its roll; a side with no effect says so.
pub(super) fn rows(s: &Session, outcomes: &[EventOutcome], goes_on: bool) -> Vec<EffectRow> {
    let mut out: Vec<EffectRow> = outcomes.iter().map(|o| outcome_row(s, o)).collect();
    if goes_on {
        out.push(EffectRow {
            role: EffectRole::GoesOn,
            icon: Icon::Stairs,
            text: goes_on_text(s.voice().language()),
            card: None,
        });
    }
    if out.is_empty() {
        out.push(outcome_row(s, &EventOutcome::Nothing));
    }
    out.sort_by_key(|row| row.role);
    out
}

fn outcome_row(s: &Session, o: &EventOutcome) -> EffectRow {
    use EffectRole::{Cost, Curse, Gain, Neutral};
    let (role, icon) = match o {
        EventOutcome::Life(n) if *n < 0 => (Cost, Icon::Hearts),
        EventOutcome::Life(_) => (Gain, Icon::HeartPlus),
        EventOutcome::PayShards(_) => (Cost, Icon::TwoCoins),
        EventOutcome::Shards(..) => (Gain, Icon::TwoCoins),
        EventOutcome::NextFight(n) if *n > 0 => (Cost, Icon::CrossedSwords),
        EventOutcome::NextFight(_) => (Gain, Icon::CrossedSwords),
        EventOutcome::GainCurse(_) => (Curse, Icon::BrokenSkull),
        EventOutcome::Card(_) => (Gain, Icon::CardJoker),
        EventOutcome::PickStaple(_) => (Gain, Icon::CardPick),
        EventOutcome::PickRare(_) => (Gain, Icon::FlatStar),
        EventOutcome::UnlockPower => (Gain, Icon::StarSwirl),
        EventOutcome::GenericRelic | EventOutcome::Relic(_) => (Gain, Icon::CheckedShield),
        EventOutcome::RemoveCard => (Gain, Icon::Tombstone),
        EventOutcome::SwapCard => (Gain, Icon::Cycle),
        EventOutcome::CopyCard => (Gain, Icon::Stack),
        EventOutcome::Nothing => (Neutral, Icon::ReturnArrow),
    };
    let card = match o {
        EventOutcome::Card(id) | EventOutcome::GainCurse(id) => s.content.cards.find(id),
        _ => None,
    };
    EffectRow {
        role,
        icon,
        text: outcome_text(s.voice().language(), &s.content, o),
        card: card.map(|id| named(s, id)),
    }
}

/// What the run got, as a row.
pub(super) fn gain_row(s: &Session, archetype: &str, gain: &Gain) -> EffectRow {
    use EffectRole::{Cost, Curse, Neutral};
    let won = EffectRole::Gain;
    let curse = |id: CardId| s.content.cards.get(id).curse;
    let (role, icon, card) = match gain {
        Gain::Life(n) if *n < 0 => (Cost, Icon::Hearts, None),
        Gain::Life(_) => (won, Icon::HeartPlus, None),
        Gain::ShardsPaid(_) => (Cost, Icon::TwoCoins, None),
        Gain::Shards(_) => (won, Icon::TwoCoins, None),
        Gain::NextFight(n) if *n > 0 => (Cost, Icon::CrossedSwords, None),
        Gain::NextFight(_) => (won, Icon::CrossedSwords, None),
        Gain::Card(id) if curse(*id) => (Curse, Icon::BrokenSkull, Some(*id)),
        Gain::Card(id) => (won, Icon::CardJoker, Some(*id)),
        Gain::Swapped { to, .. } => (won, Icon::Cycle, Some(*to)),
        Gain::Removed(_) => (won, Icon::Tombstone, None),
        Gain::Power(_) => (won, Icon::StarSwirl, None),
        Gain::CardReward => (won, Icon::CardPick, None),
        Gain::Relic(Some(_)) => (won, Icon::CheckedShield, None),
        Gain::Relic(None) | Gain::Nothing => (Neutral, Icon::ReturnArrow, None),
    };
    EffectRow {
        role,
        icon,
        text: gain_text(s.voice().language(), &s.content, archetype, gain),
        card: card.map(|id| named(s, id)),
    }
}
