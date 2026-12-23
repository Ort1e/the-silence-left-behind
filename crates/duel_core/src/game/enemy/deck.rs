//! A piloted side has no deck and no hand: its current pool is its deck, a searched card is reserved for its next
//! summon or spell and trap, and it uses its graveyard and Ignition effects by itself, in its own turn.

use crate::card::{Action, CardId, Filter, Kind, Trigger};
use crate::game::{Deed, LogEntry};
use crate::game::{Game, How, Pile, QueuedStep, Spot, Who, Zone};

impl Game {
    /// The cards of `w`'s current pool that match, without those it has on the field.
    pub(in crate::game) fn pool_deck(&self, w: Who, f: &Filter) -> Vec<CardId> {
        let pool = &self.ai(w).def.pools[self.ai(w).pool];
        let lists = [&pool.monsters, &pool.spells, &pool.traps];
        let mut ids: Vec<CardId> = lists.iter().flat_map(|l| self.pool_ids(w, l)).collect();
        ids.retain(|&c| f.matches(self.card(c)));
        ids
    }

    /// The matches of `f` a deck action of a piloted side can take now.
    fn pool_takes(&self, w: Who, a: &Action, f: &Filter) -> Vec<CardId> {
        let mut ids = self.pool_deck(w, f);
        match a {
            Action::SpecialSummonFromDeck(_) if self.side(w).free_monster_zone().is_none() => {
                ids.clear();
            }
            Action::SpecialSummonFromDeck(_) => ids.retain(|&c| self.card(c).kind.is_monster()),
            Action::SetFromDeck(_) => ids.retain(|&c| {
                self.card(c).kind == Kind::Trap
                    && !self.spent(w, c)
                    && self.pool_spell_trap_zone(w, c).is_some()
            }),
            _ => {}
        }
        ids
    }

    /// True if `a` takes from the deck and `w`'s pool has nothing for it.
    pub(in crate::game) fn pool_has_none(&self, w: Who, a: &Action) -> bool {
        match a {
            Action::SpecialSummonFromDeck(f)
            | Action::SearchDeck(f)
            | Action::SendFromDeckToGraveyard(f)
            | Action::SetFromDeck(f) => self.pool_takes(w, a, f).is_empty(),
            _ => false,
        }
    }

    /// A deck action of a piloted side, with a card of its pool at random. False if `a` isn't one.
    pub(in crate::game) fn resolve_from_pool(&mut self, w: Who, a: &Action) -> bool {
        let (Action::SpecialSummonFromDeck(f)
        | Action::SearchDeck(f)
        | Action::SendFromDeckToGraveyard(f)
        | Action::SetFromDeck(f)) = a
        else {
            return false;
        };
        let found = self.pool_takes(w, a, f);
        let Some(c) = self.rng.pick(&found) else {
            return true;
        };
        match a {
            Action::SpecialSummonFromDeck(_) => {
                self.summon(w, c, How::Special, Spot::Outside);
            }
            Action::SearchDeck(_) => {
                if !self.ai(w).reserved.contains(&c) {
                    self.ai_mut(w).reserved.push(c);
                }
                self.note(LogEntry::Card {
                    who: w,
                    deed: Deed::Keep,
                    card: c,
                });
            }
            Action::SetFromDeck(_) => {
                if let Some(z) = self.pool_spell_trap_zone(w, c) {
                    self.set_spell_trap(w, z, c, Spot::Outside);
                    self.focus = Some((w, Zone::SpellTrap(z)));
                    self.note(LogEntry::SetsFromPool { who: w });
                }
            }
            _ => self.send_from_pool(w, c),
        }
        true
    }

    fn send_from_pool(&mut self, w: Who, c: CardId) {
        self.land(w, c, Spot::Outside, Pile::Graveyard);
        self.note(LogEntry::Card {
            who: w,
            deed: Deed::SendFromPool,
            card: c,
        });
    }

    /// A mill or discard cost of a piloted side: `count` matching cards of its pool go to its graveyard.
    pub(in crate::game) fn pay_from_pool(&mut self, w: Who, count: u8, f: &Filter) {
        for _ in 0..count {
            let found = self.pool_deck(w, f);
            if let Some(c) = self.rng.pick(&found) {
                self.send_from_pool(w, c);
            }
        }
    }

    /// A draw: a card into your hand; a piloted side, with no hand, plays one more spell or trap this turn.
    pub(in crate::game) fn draw_for(&mut self, w: Who, n: u8) {
        for _ in 0..n {
            if !self.piloted(w) {
                self.draw(w);
            } else if self.ai(w).active {
                self.queue.steps.push_front(QueuedStep::SpellOrTrap(w));
            }
        }
    }

    /// The reserved cards of `w` that are monsters (`monsters`) or not, off its field.
    pub(in crate::game) fn reserved(&self, w: Who, monsters: bool) -> Vec<CardId> {
        let mut ids = self.ai(w).reserved.clone();
        ids.retain(|&c| self.card(c).kind.is_monster() == monsters && !self.side(w).on_field(c));
        ids
    }

    pub(in crate::game) fn unreserve(&mut self, w: Who, c: CardId) {
        self.ai_mut(w).reserved.retain(|&x| x != c);
    }

    /// Whether `w` would use this effect now: not used this turn, payable, and worth it.
    fn ability_usable(&self, w: Who, c: CardId, t: Trigger) -> bool {
        self.has_trigger(c, t)
            && !self.banished_effect_locked(w, c, t)
            && !self.side(w).used_once_per_turn.contains(&c)
            && !self.spent(w, c)
            && self.effect_payable(w, c, t)
            && !self.only_wasted(w, c, t)
    }

    /// One Ignition, banished-pile or graveyard effect, each card once a turn; then it looks for the next.
    pub(in crate::game) fn pool_ability(&mut self, w: Who) {
        let ignition = (0..self.rules.zones).find_map(|z| {
            let m = self.side(w).monsters[z].as_ref().filter(|m| !m.face_down)?;
            self.ability_usable(w, m.card, Trigger::Ignition)
                .then_some((z, m.card))
        });
        // A card of the banished cards acts from there (`BanishedIgnition`): it stays in the pile until it resolves.
        let sunken = self
            .side(w)
            .banished
            .iter()
            .position(|&c| self.ability_usable(w, c, Trigger::BanishedIgnition));
        let buried = self
            .side(w)
            .graveyard
            .iter()
            .position(|&c| self.ability_usable(w, c, Trigger::BanishFromGraveyard));
        let (card, trigger, zone) = if let Some((z, c)) = ignition {
            (c, Trigger::Ignition, Some(z))
        } else if let Some(i) = sunken {
            (self.side(w).banished[i], Trigger::BanishedIgnition, None)
        } else if let Some(i) = buried {
            let c = self.move_card(w, Pile::Graveyard, i, Pile::Banished);
            (c, Trigger::BanishFromGraveyard, None)
        } else {
            return;
        };
        self.side_mut(w).used_once_per_turn.push(card);
        self.note(LogEntry::Card {
            who: w,
            deed: Deed::ActivateEffect,
            card,
        });
        self.queue.steps.push_front(QueuedStep::Ability(w));
        // Only a monster's effect can be answered.
        if self.card(card).kind.is_monster() {
            self.queue.steps.push_front(QueuedStep::Effect {
                who: w,
                card,
                trigger,
                zone,
            });
        } else {
            self.resolve_pool_effect(w, card, trigger, zone);
        }
        // `BanishFromGraveyard` only: its cost just banished the card, so its banish effects and the relic wait.
        if trigger == Trigger::BanishFromGraveyard {
            self.graveyard_banished(w, &[card]);
        }
    }
}
