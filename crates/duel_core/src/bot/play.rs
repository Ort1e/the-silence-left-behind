//! The one loop that plays a fight to its end with a pilot, and the step limits every bot-driven fight or run shares.

use super::Pilot;
use crate::game::{Game, PlayerAction};

/// A fight still on after this many bot actions is a timeout (lost).
pub const MAX_STEPS: usize = 5000;
/// More choices than any run has (nodes, picks, events): a guard.
pub const LONGEST: usize = 500;

/// Where `play_out` stands, for its callback.
pub enum Beat<'a> {
    /// The pilot chose this action; it is applied next.
    Chose(&'a PlayerAction),
    /// An action or a stepping fight's `step()` was just applied.
    Applied,
}

/// Plays `g` with `pilot` until it ends or `limit` actions were applied, and returns how many were. A stepping fight
/// runs its queued steps one `step()` at a time; they don't count. `on` sees every beat (`|_, _| {}` for none).
pub fn play_out(
    g: &mut Game,
    pilot: &mut dyn Pilot,
    limit: usize,
    mut on: impl FnMut(&mut Game, Beat<'_>),
) -> usize {
    let mut actions = 0;
    while g.outcome.is_none() && actions < limit {
        if g.stepping && g.busy() {
            g.step();
        } else {
            let legal = g.legal_actions();
            let a = pilot.choose(g, &legal);
            on(g, Beat::Chose(&a));
            g.apply(a).expect("a pilot chooses a legal action");
            actions += 1;
        }
        on(g, Beat::Applied);
    }
    actions
}

/// The greedy bot's choice in `g`, as its index in `legal_actions()`: for front ends that apply moves by index.
pub fn pick(g: &Game) -> usize {
    let legal = g.legal_actions();
    let chosen = super::choose(g, &legal);
    legal
        .iter()
        .position(|a| *a == chosen)
        .expect("the bot chooses a legal action")
}
