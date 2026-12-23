//! The lines of the turn in one imagined fight: a beam search. Each line is also played to its end by the greedy bot
//! (the rest of the turn, then the enemy's turn), so a line cut short still has a value.

use super::{Limits, Weights, value};
use crate::bot;
use crate::game::{Game, PlayerAction};

/// Most actions of a line played to its end (no turn is that long: a guard).
const LONGEST: usize = 300;
/// Below this two lines are the same one in another order.
const SAME: f64 = 1e-9;

struct Line {
    game: Game,
    /// The action it starts with.
    first: usize,
    value: f64,
}

/// The fight the lines start from, and what they share.
struct Start<'a> {
    weights: &'a Weights,
    turn: u32,
    /// The decision is an answer in the enemy's turn: its later answers are part of the line.
    answering: bool,
    /// The enemy's next turn has the same chances in every line.
    chances: u64,
}

impl Start<'_> {
    /// The player's next turn began, or the fight ended.
    fn over(&self, g: &Game) -> bool {
        g.outcome.is_some() || g.turn != self.turn
    }

    fn play(&self, g: &mut Game, a: PlayerAction) {
        g.log_mut().clear();
        if a == PlayerAction::EndTurn {
            g.reseed(self.chances);
        }
        g.apply_legal(a);
    }

    /// What the line is worth if the greedy bot plays the rest of it.
    fn finish(&self, mut g: Game) -> f64 {
        for _ in 0..LONGEST {
            if self.over(&g) {
                break;
            }
            let actions = g.legal_actions();
            if actions.is_empty() {
                break;
            }
            let a = bot::choose(&g, &actions);
            self.play(&mut g, a);
        }
        value::of(&g, self.weights)
    }

    /// `from` with `a` played, its value, and whether the line can go on.
    fn next(&self, from: &Game, a: PlayerAction, first: usize) -> (Line, bool) {
        let mut game = from.clone();
        game.quiet = true;
        self.play(&mut game, a);
        let open = !self.over(&game) && (self.answering || !game.enemy_turn());
        let value = self.finish(game.clone());
        (Line { game, first, value }, open)
    }
}

/// The best value found for each of `actions`, the choices of the moment in `world`.
pub(super) fn values(
    world: &Game,
    actions: &[PlayerAction],
    chances: u64,
    limits: Limits,
    weights: &Weights,
) -> Vec<f64> {
    let start = Start {
        weights,
        turn: world.turn,
        answering: world.enemy_turn(),
        chances,
    };
    let mut best = vec![f64::NEG_INFINITY; actions.len()];
    let mut lines: Vec<Line> = Vec::new();
    for (first, a) in actions.iter().enumerate() {
        let (line, open) = start.next(world, a.clone(), first);
        best[first] = line.value;
        if open {
            lines.push(line);
        }
    }
    let mut left = limits.nodes;
    while left > 0 && !lines.is_empty() && !best.iter().any(|&v| v >= value::WON) {
        let mut next: Vec<Line> = Vec::new();
        'beam: for line in widest(lines, limits.beam) {
            for a in line.game.legal_actions() {
                if left == 0 {
                    break 'beam;
                }
                left -= 1;
                let (child, open) = start.next(&line.game, a, line.first);
                best[child.first] = best[child.first].max(child.value);
                if open {
                    next.push(child);
                }
            }
        }
        lines = next;
    }
    best
}

/// The `n` best lines, one of each value: the same line in two orders counts once.
fn widest(mut lines: Vec<Line>, n: usize) -> Vec<Line> {
    lines.sort_by(|a, b| b.value.total_cmp(&a.value));
    lines.dedup_by(|a, b| (a.value - b.value).abs() < SAME);
    lines.truncate(n);
    lines
}
