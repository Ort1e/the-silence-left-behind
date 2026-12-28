//! Which sounds the events of an update make.

use crate::view::EventView;
use duel_core::Outcome;
use duel_core::game::Spot;

/// What just happened on screen, as a sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cue {
    // Lowest priority first: a front end that plays one sound per update plays the last one.
    Hover,
    Click,
    Card,
    Summon,
    Attack,
    /// A boss's next act begins.
    Act,
    Damage,
    Lose,
    Win,
}

/// The sound of one event, if it makes one.
pub(crate) fn cue(e: &EventView) -> Option<Cue> {
    match e {
        EventView::Moved { from, to, .. } => moved(from.spot, to.spot),
        EventView::Attack { .. } => Some(Cue::Attack),
        EventView::TurnedUp { .. } => Some(Cue::Summon),
        EventView::ActBegan { .. } => Some(Cue::Act),
        EventView::PositionChanged { .. } | EventView::TurnedDown { .. } => Some(Cue::Card),
        EventView::Activated { .. } | EventView::Equipped { .. } => Some(Cue::Card),
        EventView::LifeChanged { from, to, paid, .. } => {
            (to < from && !paid).then_some(Cue::Damage)
        }
        EventView::Ended(Outcome::Won) => Some(Cue::Win),
        EventView::Ended(Outcome::Lost) => Some(Cue::Lose),
        _ => None,
    }
}

/// The sound of a card that moves.
fn moved(from: Spot, to: Spot) -> Option<Cue> {
    let monster = |s: Spot| matches!(s, Spot::Monster(_));
    (monster(to) && !monster(from)).then_some(Cue::Summon)
}
