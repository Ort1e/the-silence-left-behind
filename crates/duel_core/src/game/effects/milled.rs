//! Milled cards: the top of a deck, or a pool, sent to the graveyard, and the effects that happen then.

use crate::card::{CardId, CounterSource, Filter, Trigger};
use crate::game::{Deed, LogEntry, Note, Shortage};
use crate::game::{Game, Pile, QueuedStep, Source, Spot, Who};

impl Game {
    /// `MillTopOfDeck`: `w` mills `n` cards from the top of the opponent's deck, or, if it has no deck, at random
    /// from its current pool (monsters). No card to take: a fatigue counter. A pool is a clock: past turn x
    /// `pool_clock_percent` cards taken, each one is a fatigue counter too.
    pub(in crate::game) fn mill_top_of_deck(&mut self, w: Who, n: u8) {
        let o = w.other();
        for _ in 0..n {
            if self.outcome.is_some() {
                return;
            }
            let from_pool = self.piloted(o);
            let taken = if from_pool {
                self.mill_one_from_pool(o, true)
            } else {
                let top = self.side(o).deck.len().checked_sub(1);
                top.map(|i| self.move_card(o, Pile::Deck, i, Pile::Graveyard))
            };
            let Some(c) = taken else {
                self.fatigue(o, Shortage::NothingToMill);
                continue;
            };
            self.note(LogEntry::About {
                card: c,
                note: Note::Milled { from_pool },
            });
            self.side_mut(o).taken += 1;
            self.was_milled(o, c);
            if !from_pool {
                self.opponent_was_milled(w);
            }
            self.add_counters(w, CounterSource::Milled);
            let clock = u64::from(self.turn) * u64::from(self.rules.pool_clock_percent);
            if from_pool && u64::from(self.side(o).taken) * 100 >= clock {
                self.fatigue(o, Shortage::OutOfTime);
            }
        }
    }

    /// `MillSelf` (monsters of the pool) and the cost `Mill` (any card of it) of a piloted side: `n` random cards of
    /// its pool go to its graveyard. Each counts for its `CounterSource::Milled`.
    pub(in crate::game) fn mill_self(&mut self, w: Who, n: u8, monsters_only: bool) {
        if !self.piloted(w) {
            return;
        }
        for _ in 0..n {
            if self.outcome.is_some() {
                return;
            }
            let Some(c) = self.mill_one_from_pool(w, monsters_only) else {
                return;
            };
            self.note(LogEntry::Card {
                who: w,
                deed: Deed::SendFromPool,
                card: c,
            });
            self.was_milled(w, c);
            self.add_counters(w, CounterSource::Milled);
        }
    }

    /// A random card (a monster, or any) of `w`'s current pool, sent to its graveyard.
    fn mill_one_from_pool(&mut self, w: Who, monsters_only: bool) -> Option<CardId> {
        let found = if monsters_only {
            let pool = &self.ai(w).def.pools[self.ai(w).pool];
            self.pool_ids(w, &pool.monsters)
        } else {
            self.pool_deck(w, &Filter::default())
        };
        let c = self.rng.pick(&found)?;
        self.land(w, c, Spot::Outside, Pile::Graveyard);
        Some(c)
    }

    /// `c` of `w` was just milled. Its `WhenMilled` effect (once a turn, a piloted side only) waits in the enemy's
    /// queue: it never acts in the middle of a battle.
    fn was_milled(&mut self, w: Who, c: CardId) {
        let t = Trigger::WhenMilled;
        if self.outcome.is_some()
            || !self.piloted(w)
            || !self.has_trigger(c, t)
            || self.side(w).used_once_per_turn.contains(&c)
            || self.only_wasted(w, c, t)
            || !self.effect_payable(w, c, t)
        {
            return;
        }
        self.side_mut(w).used_once_per_turn.push(c);
        self.queue.steps.push_front(QueuedStep::Effect {
            who: w,
            card: c,
            trigger: t,
            zone: None,
        });
    }

    /// A card of `w`'s opponent was just milled from its deck: each face-up monster or spell of `w` with
    /// `WhenOpponentMilled` (a piloted side only, once a turn per name) waits in its queue.
    pub(in crate::game) fn opponent_was_milled(&mut self, w: Who) {
        let t = Trigger::WhenOpponentMilled;
        if self.outcome.is_some() || !self.piloted(w) {
            return;
        }
        let mut found: Vec<(CardId, Option<usize>)> = Vec::new();
        for (src, e) in self.active_effects(w) {
            let zone = match src {
                Source::Monster(z, _) => Some(z),
                _ => None,
            };
            if e.trigger == t && !found.iter().any(|&(c, _)| c == src.card()) {
                found.push((src.card(), zone));
            }
        }
        for (c, zone) in found {
            if self.side(w).used_once_per_turn.contains(&c)
                || self.only_wasted(w, c, t)
                || !self.effect_payable(w, c, t)
            {
                continue;
            }
            self.side_mut(w).used_once_per_turn.push(c);
            self.queue.steps.push_front(QueuedStep::Effect {
                who: w,
                card: c,
                trigger: t,
                zone,
            });
        }
    }
}
