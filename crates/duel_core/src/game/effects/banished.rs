//! Banished cards that act, what banishes them, and what comes back (both sides).

use crate::card::{Action, CardId, CounterSource, Effect, Filter, Trigger};
use crate::game::{Deed, LogEntry, Note, Shortage};
use crate::game::{Game, How, Pile, QueuedStep, Source, Spot, Who};

impl Game {
    pub(in crate::game) fn has_trigger(&self, c: CardId, t: Trigger) -> bool {
        self.card(c).effects.iter().any(|e| e.trigger == t)
    }

    /// Where a destroyed monster `c` of `w` goes: banished under its own side's `BanishDestroyed` or the
    /// opponent's `BanishOpponentDestroyed`, else to the graveyard.
    pub(in crate::game) fn destroyed_to(&self, w: Who, c: CardId) -> Pile {
        let d = self.card(c);
        let own = |_: Source, e: &Effect| {
            matches!(&e.action, Action::BanishDestroyed(f) if f.matches(d)).then_some(())
        };
        let theirs = |_: Source, e: &Effect| {
            matches!(&e.action, Action::BanishOpponentDestroyed(f) if f.matches(d)).then_some(())
        };
        let banished = self.in_force(w, own).next().is_some()
            || self.in_force(w.other(), theirs).next().is_some();
        if banished {
            Pile::Banished
        } else {
            Pile::Graveyard
        }
    }

    /// `c` of `w` was just banished. Its effect waits for the current resolution to end, in both turns: it never
    /// comes back in the middle of a battle. Its banished-pile return effects also wait until the next turn. The
    /// enemy's effect waits in its step queue, yours is asked for (`Prompt::Trigger`).
    pub(in crate::game) fn was_banished(&mut self, w: Who, c: CardId) {
        if self.outcome.is_some() {
            return;
        }
        if !self.side(w).banished_this_turn.contains(&c) {
            self.side_mut(w).banished_this_turn.push(c);
        }
        self.add_counters(w, CounterSource::Banished);
        if !self.banish_acts(w, c, None) {
            return;
        }
        self.side_mut(w).used_once_per_turn.push(c);
        if !self.piloted(w) {
            self.queue_pending(c, Trigger::OnBanished, None);
            return;
        }
        self.queue.steps.push_front(QueuedStep::Effect {
            who: w,
            card: c,
            trigger: Trigger::OnBanished,
            zone: None,
        });
    }

    /// Whether `c`'s banished-pile return effect is locked by a banish earlier this turn.
    pub(in crate::game) fn banished_effect_locked(&self, w: Who, c: CardId, t: Trigger) -> bool {
        matches!(t, Trigger::BanishedIgnition | Trigger::BanishedQuick)
            && self.side(w).banished_this_turn.contains(&c)
    }

    /// True if banishing `c` would do something now. `leaves`: the zone it would leave.
    pub(in crate::game) fn banish_acts(&self, w: Who, c: CardId, leaves: Option<usize>) -> bool {
        let t = Trigger::OnBanished;
        self.has_trigger(c, t)
            && !self.spent(w, c)
            && !self.side(w).used_once_per_turn.contains(&c)
            && (leaves.is_some() || !self.only_wasted(w, c, t))
            && self.effect_payable(w, c, t)
    }

    /// `c` comes back from the banished cards, if there is room; `BoostOnReturn` of its side boosts it.
    pub(in crate::game) fn return_banished(&mut self, w: Who, c: CardId) {
        if self.side(w).free_monster_zone().is_none() {
            return;
        }
        let Some(i) = self.side(w).banished.iter().rposition(|&x| x == c) else {
            return;
        };
        let (c, from) = self.take(w, Pile::Banished, i);
        let Some(z) = self.summon(w, c, How::Special, from) else {
            return;
        };
        let boosts: Vec<(CardId, i32)> = self
            .active_effects(w)
            .filter_map(|(src, e)| match e.action {
                Action::BoostOnReturn(n) => Some((src.card(), n)),
                _ => None,
            })
            .collect();
        for (x, n) in boosts {
            if let Some(m) = self.side_mut(w).monsters[z].as_mut() {
                m.turn_boost += n;
                crate::used::applied(&self.reg, x, &Action::BoostOnReturn(n));
                self.note(LogEntry::ReturnBoost {
                    source: x,
                    card: c,
                    amount: n,
                });
            }
        }
    }

    /// The monsters of the current pool, or beyond it, that act if `w` banishes them now.
    pub(in crate::game) fn banishable_from_pool(&self, w: Who, f: &Filter) -> Vec<CardId> {
        let pool = &self.ai(w).def.pools[self.ai(w).pool];
        let mut ids = self.pool_ids(w, &pool.monsters);
        ids.extend(self.pool_ids(w, &pool.beyond));
        ids.retain(|&c| f.matches(self.card(c)) && self.banish_acts(w, c, None));
        ids
    }

    /// `BanishFromDeck`: you banish the matching monster picked (`choice`) or the first; a piloted side, with no
    /// deck, one of its pool that acts.
    pub(in crate::game) fn banish_from_deck(&mut self, w: Who, f: &Filter, choice: Option<CardId>) {
        if !self.piloted(w) {
            let Some(i) = self.find(w, Pile::Deck, f, choice) else {
                return;
            };
            let c = self.move_card(w, Pile::Deck, i, Pile::Banished);
            self.note(LogEntry::Card {
                who: w,
                deed: Deed::BanishFromDeck,
                card: c,
            });
            self.was_banished(w, c);
            return;
        }
        let found = self.banishable_from_pool(w, f);
        let Some(c) = self.rng.pick(&found) else {
            return;
        };
        self.land(w, c, Spot::Outside, Pile::Banished);
        self.note(LogEntry::Card {
            who: w,
            deed: Deed::BanishFromPool,
            card: c,
        });
        self.was_banished(w, c);
    }

    /// `BanishTopOfDeck`: `w` takes `n` cards from the top of the opponent's deck, or, if it has no deck, at random
    /// from its current pool. No card to take: a fatigue counter. A pool is a clock: past turn x `pool_clock_percent`
    /// cards taken, each one is a fatigue counter too.
    pub(in crate::game) fn banish_top_of_deck(&mut self, w: Who, n: u8) {
        let o = w.other();
        for _ in 0..n {
            if self.outcome.is_some() {
                return;
            }
            let from_pool = self.piloted(o);
            let taken = if from_pool {
                let pool = &self.ai(o).def.pools[self.ai(o).pool];
                let found = self.pool_ids(o, &pool.monsters);
                let c = self.rng.pick(&found);
                if let Some(c) = c {
                    self.land(o, c, Spot::Outside, Pile::Banished);
                }
                c
            } else {
                let top = self.side(o).deck.len().checked_sub(1);
                top.map(|i| self.move_card(o, Pile::Deck, i, Pile::Banished))
            };
            let Some(c) = taken else {
                self.fatigue(o, Shortage::NothingToBanish);
                continue;
            };
            self.note(LogEntry::About {
                card: c,
                note: Note::Taken { from_pool },
            });
            self.side_mut(o).taken += 1;
            self.was_banished(o, c);
            self.add_counters(w, CounterSource::Banished);
            let clock = u64::from(self.turn) * u64::from(self.rules.pool_clock_percent);
            if from_pool && u64::from(self.side(o).taken) * 100 >= clock {
                self.fatigue(o, Shortage::OutOfTime);
            }
        }
    }

    /// `BanishFromOwnGraveyard`: the matching card of your graveyard picked (`choice`) or the first, banished.
    pub(in crate::game) fn banish_from_graveyard(
        &mut self,
        w: Who,
        f: &Filter,
        choice: Option<CardId>,
    ) {
        let Some(i) = self.find(w, Pile::Graveyard, f, choice) else {
            return;
        };
        let c = self.banish_graveyard_card(w, i, false);
        self.graveyard_banished(w, &[c]);
    }

    /// Moves card `i` of `w`'s graveyard to the banished pile and logs it ("You banish X from the graveyard.").
    /// Its effect and the relic wait for `graveyard_banished`, once every card of the same cost or effect is gone.
    pub(in crate::game) fn banish_graveyard_card(
        &mut self,
        w: Who,
        i: usize,
        as_material: bool,
    ) -> CardId {
        let c = self.move_card(w, Pile::Graveyard, i, Pile::Banished);
        self.note(LogEntry::Card {
            who: w,
            deed: Deed::BanishFromGraveyard { as_material },
            card: c,
        });
        c
    }

    /// `gone` just left `w`'s graveyard for the banished pile: each one's banish effect, in order, then the relic
    /// (`on_graveyard_banish`) once if any card went.
    pub(in crate::game) fn graveyard_banished(&mut self, w: Who, gone: &[CardId]) {
        for &c in gone {
            self.was_banished(w, c);
        }
        if !gone.is_empty() {
            self.on_graveyard_banish(w);
        }
    }
}
