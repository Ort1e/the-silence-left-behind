//! Effect costs: what can be paid, and paying it.

use crate::card::{CardId, Cost, Filter, Trigger};
use crate::game::{CostPick, Decider, Exit, Game, Pile, Prompt, Resolution, Who};
use crate::game::{Deed, LogEntry};

impl Game {
    /// The cost of `c`'s effect with this trigger (the cost is the effect's: the trigger itself costs nothing).
    pub(crate) fn effect_cost(&self, c: CardId, t: Trigger) -> Option<&Cost> {
        let mut effects = self.card(c).effects.iter().filter(|e| e.trigger == t);
        effects.find_map(|e| e.cost.as_ref())
    }

    /// True if `w` can pay `c` now. `source`: the monster whose effect it is (a cost that takes from the monster
    /// itself needs it).
    pub(in crate::game) fn cost_payable(&self, w: Who, c: &Cost, source: Option<CardId>) -> bool {
        let s = self.side(w);
        let (pile, count, f) = match c {
            Cost::Banish { count, filter } => (&s.graveyard, count, filter),
            Cost::ShuffleBanished { count, filter } => (&s.banished, count, filter),
            // A piloted side pays them from its pool.
            Cost::Discard { filter, .. } if self.piloted(w) => {
                return !self.pool_deck(w, filter).is_empty();
            }
            Cost::Mill { .. } if self.piloted(w) => return true,
            Cost::Discard { count, filter } => (&s.hand, count, filter),
            Cost::Tribute { count, filter } | Cost::BanishField { count, filter } => {
                let n = s
                    .monsters
                    .iter()
                    .flatten()
                    .filter(|m| filter.matches(self.card(m.card)))
                    .count();
                return n >= usize::from(*count);
            }
            Cost::Life(n) => return self.life_payable(w, self.life_cost(w, *n)),
            Cost::Detach { count } => {
                let own = s.monsters.iter().flatten();
                return own
                    .filter(|m| Some(m.card) == source)
                    .any(|m| m.materials.len() >= usize::from(*count));
            }
            Cost::Mill { count } => return s.deck.len() >= self.mill_amount(w, *count).into(),
        };
        pile.iter().filter(|&&x| f.matches(self.card(x))).count() >= usize::from(*count)
    }

    /// True if you can pay the cost of the spell `c` from your hand (it can't discard itself).
    pub(in crate::game) fn spell_cost_payable(&self, c: CardId) -> bool {
        match self.effect_cost(c, Trigger::OnActivate) {
            None => true,
            Some(Cost::Discard { count, filter }) => {
                let hand = self.board.player.hand.iter();
                let fit = hand.filter(|&&x| filter.matches(self.card(x))).count();
                let own = usize::from(filter.matches(self.card(c)));
                fit >= usize::from(*count) + own
            }
            Some(cost) => self.cost_payable(Who::Player, cost, None),
        }
    }

    /// Index of the card a cost takes from `pile`: one that acts when banished, then one without a graveyard
    /// effect (those are worth keeping), else the last match.
    pub(in crate::game) fn cost_pick(&self, pile: &[CardId], f: &Filter) -> Option<usize> {
        let ok: Vec<usize> = (0..pile.len())
            .filter(|&i| f.matches(self.card(pile[i])))
            .collect();
        let acts = |i: usize, t: Trigger| self.has_trigger(pile[i], t);
        let mut found = ok.iter().copied();
        found
            .find(|&i| acts(i, Trigger::OnBanished))
            .or_else(|| {
                let mut found = ok.iter().copied();
                found.find(|&i| !acts(i, Trigger::BanishFromGraveyard))
            })
            .or(ok.last().copied())
    }

    /// Pays `c` for `w`, whose decider is `d` (a pilot discards and mills from its pool). `zone`: the monster whose
    /// effect it is (a cost that takes from the monster itself needs it).
    pub(in crate::game) fn pay_cost(&mut self, d: Decider, w: Who, c: &Cost, zone: Option<usize>) {
        crate::used::note("Cost", || format!("{c:?}"), || None);
        match c {
            Cost::Banish { count, filter } => {
                let mut gone: Vec<CardId> = Vec::new();
                for _ in 0..*count {
                    if let Some(i) = self.paid_index(w, Pile::Graveyard, filter) {
                        gone.push(self.banish_graveyard_card(w, i, false));
                    }
                }
                self.graveyard_banished(w, &gone);
            }
            Cost::ShuffleBanished { count, filter } => {
                for _ in 0..*count {
                    if let Some(i) = self.paid_index(w, Pile::Banished, filter) {
                        let x = self.move_card(w, Pile::Banished, i, Pile::Deck);
                        self.note(LogEntry::Card {
                            who: w,
                            deed: Deed::ShuffleBack,
                            card: x,
                        });
                    }
                }
                self.shuffle_deck(w);
            }
            Cost::Tribute { count, filter } => self.pay_tribute(w, *count, filter),
            Cost::BanishField { count, filter } => self.pay_banish_field(w, *count, filter),
            Cost::Detach { count } => {
                let Some(z) = zone else { return };
                for _ in 0..*count {
                    if let Some(m) = self.detach(w, z) {
                        self.note(LogEntry::Card {
                            who: w,
                            deed: Deed::Detach,
                            card: m,
                        });
                    }
                }
            }
            Cost::Life(n) => {
                let n = self.life_cost(w, *n);
                if n > 0 {
                    self.pay_life(w, n);
                }
            }
            Cost::Mill { count } if d == Decider::Pilot => {
                self.mill_self(w, self.mill_amount(w, *count), false);
            }
            Cost::Discard { count, filter } if d == Decider::Pilot => {
                self.pay_from_pool(w, *count, filter);
            }
            Cost::Mill { count } => self.mill(w, self.mill_amount(w, *count)),
            Cost::Discard { count, filter } => {
                for _ in 0..*count {
                    let m = self.matching(&self.side(w).hand, filter);
                    if let Some(&c) = m.last() {
                        self.discard(w, c);
                    }
                }
            }
        }
    }

    /// `Cost::Tribute`: the monsters you picked, else the lowest ATK ones, go to the graveyard.
    fn pay_tribute(&mut self, w: Who, count: u8, filter: &Filter) {
        for _ in 0..count {
            let usual = self.cost_monsters(w, filter).first().copied();
            if let Some(z) = self.paid_zone(w).or(usual)
                && let Some(m) = self.leave_field(w, z, Exit::To(Pile::Graveyard))
            {
                self.note(LogEntry::Card {
                    who: w,
                    deed: Deed::Tribute,
                    card: m.card,
                });
            }
        }
    }

    /// `Cost::BanishField`: all are banished before any of their answers.
    fn pay_banish_field(&mut self, w: Who, count: u8, filter: &Filter) {
        let mut gone: Vec<CardId> = Vec::new();
        for _ in 0..count {
            let zones = self.cost_monsters(w, filter);
            let acts = zones.iter().copied().find(|&z| {
                let m = self.side(w).monsters[z].as_ref();
                m.is_some_and(|m| self.banish_acts(w, m.card, Some(z)))
            });
            if let Some(z) = self.paid_zone(w).or(acts).or(zones.first().copied())
                && let Some(m) = self.leave_field(w, z, Exit::To(Pile::Banished))
            {
                self.note(LogEntry::Card {
                    who: w,
                    deed: Deed::Banish,
                    card: m.card,
                });
                gone.push(m.card);
            }
        }
        for x in gone {
            self.was_banished(w, x);
        }
    }

    /// The zone you picked for the next monster of a cost, if any.
    fn paid_zone(&mut self, w: Who) -> Option<usize> {
        match self.next_paid(w) {
            Some(CostPick::Zone(z)) => Some(z),
            _ => None,
        }
    }

    /// The zones of `w`'s monsters a cost can take, lowest ATK first.
    pub(in crate::game) fn cost_monsters(&self, w: Who, f: &Filter) -> Vec<usize> {
        let fits = |z: &usize| {
            let m = self.side(w).monsters[*z].as_ref();
            m.is_some_and(|m| f.matches(self.card(m.card)))
        };
        let mut zones: Vec<usize> = (0..self.rules.zones).filter(fits).collect();
        zones.sort_by_key(|&z| self.atk(w, z));
        zones
    }

    /// Sends `c` from `w`'s hand to the graveyard (a discard cost).
    pub(in crate::game) fn discard(&mut self, w: Who, c: CardId) {
        if let Some(i) = self.side(w).hand.iter().position(|&x| x == c) {
            // Paid through its question (`discard_cost`) as well as by `pay_cost`: noted here, for the docs.
            crate::used::note("Cost", || "Discard".into(), || None);
            let x = self.move_card(w, Pile::Hand, i, Pile::Graveyard);
            self.note(LogEntry::Card {
                who: w,
                deed: Deed::DiscardAsCost,
                card: x,
            });
        }
    }

    /// Pays the `trigger` effect cost of `r`'s card, the way `d` decides. False if a person's discard with a choice
    /// asks which card first (`Prompt::DiscardCost`): its answer pays the rest and resolves the effect. A pilot takes
    /// the cost from where its card is now.
    pub(in crate::game) fn pay_effect_cost(
        &mut self,
        d: Decider,
        trigger: Trigger,
        r: &Resolution,
    ) -> bool {
        let Some(card) = r.card else { return true };
        let w = r.who;
        match (d, self.effect_cost(card, trigger).cloned()) {
            (_, None) => {}
            (Decider::Prompt, Some(Cost::Discard { count, filter })) => {
                return self.discard_cost(trigger, r, count, filter);
            }
            (Decider::Prompt, Some(c)) => self.pay_cost(d, w, &c, r.zone),
            (Decider::Pilot, Some(c)) => {
                let zone = self
                    .side(w)
                    .monsters
                    .iter()
                    .position(|m| m.as_ref().is_some_and(|m| m.card == card));
                self.pay_cost(d, w, &c, zone);
            }
        }
        true
    }

    /// Your discard cost with `count` cards left to pay: asks which one while there is a choice
    /// (distinct cards), discards the only one otherwise. True once paid; false while a prompt asks.
    pub(in crate::game) fn discard_cost(
        &mut self,
        trigger: Trigger,
        r: &Resolution,
        count: u8,
        filter: Filter,
    ) -> bool {
        let Some(card) = r.card else { return true };
        let mut left = count;
        while left > 0 {
            let hand = &self.board.player.hand;
            let mut options: Vec<usize> = Vec::new();
            for (i, &c) in hand.iter().enumerate() {
                if filter.matches(self.card(c)) && !options.iter().any(|&j| hand[j] == c) {
                    options.push(i);
                }
            }
            match options.as_slice() {
                [] => break,
                [only] => self.discard(Who::Player, self.board.player.hand[*only]),
                _ => {
                    self.queue.prompt = Some(Prompt::DiscardCost {
                        card,
                        trigger,
                        zone: r.zone,
                        target: r.target,
                        count: left,
                        filter,
                        options,
                    });
                    return false;
                }
            }
            left -= 1;
        }
        true
    }
}
