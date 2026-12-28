//! What the question bar says happened, made from the events. The log is not read here.

use crate::text::{Attacked, Told};
use crate::view::EventView;
use duel_core::game::{Place, Spot};
use duel_core::{CardId, Game, Who};

/// Kept as facts, so the language can change: the session turns them into sentences.
#[derive(Debug, Default)]
pub(super) struct Story {
    /// The last enemy step.
    pub step: Vec<Told>,
    /// Your last action, when an enemy card answered it.
    pub answer: Vec<Told>,
    /// Since your turn started in the last enemy step, until you act.
    pub turn_start: Option<Vec<Told>>,
}

/// One update of the engine.
#[derive(Debug, Default)]
pub(super) struct Update {
    /// An enemy card answered you: one was activated, or a card you activated was negated.
    pub answered: bool,
    pub told: Vec<Told>,
    /// What was told since your turn started, if it did.
    pub turn_start: Option<Vec<Told>>,
}

impl Update {
    pub fn read(&mut self, g: &Game, e: &EventView) {
        if let EventView::TurnStarted { who, .. } = e {
            self.turn_start = (*who == Who::Player).then(Vec::new);
        }
        if let Some(t) = told(g, e) {
            if let Some(s) = &mut self.turn_start {
                s.push(t.clone());
            }
            self.told.push(t);
        }
    }

    /// `later` happened right after (a window passed by itself): one update.
    pub fn merge(&mut self, later: Update) {
        self.answered |= later.answered;
        match (&mut self.turn_start, later.turn_start) {
            // Your turn started (again) in `later`: told from there.
            (s, Some(l)) => *s = Some(l),
            (Some(s), None) => s.extend(later.told.iter().cloned()),
            (None, None) => {}
        }
        self.told.extend(later.told);
    }
}

/// What an event says; `None`: nothing, or what it is about is hidden. `g` may be further on:
/// only its power is read.
pub fn told(g: &Game, e: &EventView) -> Option<Told> {
    Some(match *e {
        EventView::Moved {
            card,
            from,
            to,
            face_down,
        } => return moved(card, from, to, face_down),
        EventView::Activated { who, card, .. } => match card {
            Some(c) => Told::Activates { who, card: c },
            None => Told::UsesPower {
                power: g.current_power()?.id.clone(),
            },
        },
        EventView::Attack {
            who,
            target,
            attacker,
            defender,
            ..
        } => Told::Attacks {
            who,
            card: attacker,
            target: target.map(|_| defender.map_or(Attacked::FaceDown, Attacked::Monster)),
        },
        EventView::TurnedUp { who, card, .. } => Told::TurnsUp { who, card },
        EventView::TurnedDown { who, card, .. } => Told::TurnsDown { who, card },
        EventView::Negated { card, by } => Told::Negated { card, by },
        EventView::LifeChanged {
            who,
            from,
            to,
            paid: true,
        } => Told::Pays {
            who,
            amount: from - to,
            left: to,
        },
        EventView::LifeChanged { who, from, to, .. } if to < from => Told::Damage {
            who,
            amount: from - to,
            left: to.max(0),
        },
        EventView::LifeChanged { who, from, to, .. } => Told::Recovers {
            who,
            amount: to - from,
        },
        EventView::Fatigue { who, count } => Told::Fatigue { who, count },
        _ => return None,
    })
}

fn moved(card: Option<CardId>, from: Place, to: Place, face_down: bool) -> Option<Told> {
    let who = to.who;
    let on_field = |s| matches!(s, Spot::Monster(_) | Spot::SpellTrap(_) | Spot::Field);
    match to.spot {
        Spot::Monster(_) if matches!(from.spot, Spot::Monster(_)) => return None,
        Spot::Monster(_) if face_down => return Some(Told::SetsMonster { who }),
        Spot::SpellTrap(_) => {
            // Face-up: its activation is told.
            return (face_down && !on_field(from.spot)).then_some(Told::SetsCard { who });
        }
        _ => {}
    }
    let card = card?;
    Some(match (from.spot, to.spot) {
        (_, Spot::Monster(_)) => Told::Summoned { who, card },
        // A card that was played goes where it goes: its activation is told.
        (Spot::Played, _) => return None,
        (_, Spot::Hand(_)) if who == Who::Player => Told::ToHand { card },
        (_, Spot::Graveyard(_)) => Told::ToGraveyard { who, card },
        (_, Spot::Banished(_)) => Told::Banished { who, card },
        (_, Spot::Deck) => Told::ToDeck { who, card },
        (s, Spot::Outside) if on_field(s) => Told::LeavesField { who, card },
        _ => return None,
    })
}
