//! Banished cards back into the deck (`Action::ShuffleBanishedIntoDeck`): you pick them when the effect takes
//! up to a number (Reprise, `Prompt::Recycle`); every match otherwise (Requiem), and for the enemy.

use crate::card::{Action, CardId};
use crate::game::LogEntry;
use crate::game::{Game, Pile, Prompt, Resolution, Who};

impl Game {
    /// `w`'s banished cards that `a` can shuffle back, in the pile's order, without those already `picked`.
    pub(crate) fn recycle_options(&self, w: Who, a: &Action, picked: &[CardId]) -> Vec<CardId> {
        let Action::ShuffleBanishedIntoDeck { filter, .. } = a else {
            return vec![];
        };
        let mut left = picked.to_vec();
        let mut out = Vec::new();
        for &c in &self.side(w).banished {
            if let Some(i) = left.iter().position(|&x| x == c) {
                left.remove(i);
            } else if filter.matches(self.card(c)) {
                out.push(c);
            }
        }
        out
    }

    /// Shuffles `cards` from `w`'s banished pile into the deck (a Vestige goes back to the Vestiges),
    /// then draws if `a` draws for that many.
    pub(in crate::game) fn shuffle_back(&mut self, w: Who, a: &Action, cards: &[CardId]) {
        let Action::ShuffleBanishedIntoDeck { draw, draw_min, .. } = a else {
            return;
        };
        let mut moved = 0;
        for &c in cards {
            if let Some(i) = self.side(w).banished.iter().position(|&x| x == c) {
                let extra = self.card(c).kind.is_vestige();
                let to = if extra { Pile::Extra } else { Pile::Deck };
                self.move_card(w, Pile::Banished, i, to);
                moved += 1;
            }
        }
        self.shuffle_deck(w);
        self.note(LogEntry::Recycled {
            who: w,
            count: moved,
        });
        if moved >= *draw_min {
            self.draw_for(w, *draw);
        }
    }

    /// Your answer to `Prompt::Recycle`: one more card (`Some`), or stop. Asks again while the effect can take
    /// more, else shuffles the ones picked and goes on with the effect's other actions.
    pub(in crate::game) fn recycle(
        &mut self,
        action: Action,
        mut picked: Vec<CardId>,
        more: Option<CardId>,
        resolution: Resolution,
    ) {
        let Action::ShuffleBanishedIntoDeck { max, .. } = action else {
            return;
        };
        if let Some(c) = more {
            picked.push(c);
            let options = distinct(self.recycle_options(Who::Player, &action, &picked));
            if picked.len() < usize::from(max) && !options.is_empty() {
                self.queue.prompt = Some(Prompt::Recycle {
                    action,
                    picked,
                    resolution,
                    options,
                });
                return;
            }
        }
        self.shuffle_back(Who::Player, &action, &picked);
        self.resolve_actions(resolution);
    }
}

/// One of each card, in order.
pub(in crate::game) fn distinct(cards: Vec<CardId>) -> Vec<CardId> {
    let mut out: Vec<CardId> = Vec::new();
    for c in cards {
        if !out.contains(&c) {
            out.push(c);
        }
    }
    out
}
