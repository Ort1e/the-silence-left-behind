//! The bot that looks ahead: it plays the lines of the turn in several imagined fights (`Game::imagine`, so it never
//! sees the deck order or the enemy's hidden cards), lets the enemy answer, and compares what is left.

mod line;
mod value;

pub use value::Weights;

use super::Pilot;
use crate::game::{Game, PlayerAction};
use crate::rng::{Rng, mix};

/// How far the planner searches. Counts, never time: the same seed gives the same fight on any machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Imagined fights per decision.
    pub worlds: usize,
    /// Lines kept at each depth.
    pub beam: usize,
    /// Actions tried per imagined fight (each choice of the moment is tried anyway).
    pub nodes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            worlds: 12,
            beam: 6,
            nodes: 120,
        }
    }
}

pub struct Planner {
    seed: u64,
    /// Decisions taken so far: each one imagines its own fights.
    decisions: u64,
    limits: Limits,
    weights: Weights,
}

impl Planner {
    /// `seed`: the fight's.
    pub fn new(seed: u64) -> Self {
        Planner::with_limits(seed, Limits::default())
    }

    pub fn with_limits(seed: u64, limits: Limits) -> Self {
        Planner {
            seed,
            decisions: 0,
            limits,
            weights: Weights::default(),
        }
    }

    /// The same bot valuing the board with other weights.
    pub fn weighing(mut self, weights: Weights) -> Self {
        self.weights = weights;
        self
    }
}

impl Pilot for Planner {
    fn choose(&mut self, g: &Game, actions: &[PlayerAction]) -> PlayerAction {
        self.decisions += 1;
        let mut actions = actions.to_vec();
        // Imagined fights see one turn ahead: they can't price a recycle card thrown away.
        actions.retain(|a| !super::wasted_recycle(g, a));
        // Deck picks are listed in deck order, which is hidden.
        actions.sort_by_key(|a| match a {
            PlayerAction::Pick { card } => *card,
            _ => 0,
        });
        // The greedy choice wins ties.
        let usual = super::choose(g, &actions);
        if actions.len() < 2 {
            return usual;
        }
        let mut rng = Rng::new(mix(self.seed ^ mix(self.decisions)));
        let mut totals = vec![0.0; actions.len()];
        for _ in 0..self.limits.worlds {
            let world = g.imagine(&mut rng);
            let values = line::values(&world, &actions, rng.next_u64(), self.limits, &self.weights);
            for (total, v) in totals.iter_mut().zip(values) {
                *total += v;
            }
        }
        let best = totals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let mut tied = actions.into_iter().zip(totals).filter(|(_, t)| *t >= best);
        let first = tied.next();
        match first {
            Some((a, _)) if a != usual && !tied.any(|(b, _)| b == usual) => a,
            _ => usual,
        }
    }
}
