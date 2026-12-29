//! Life points, the fight's outcome, fatigue.

use crate::card::{Action, CardId, Trigger};
use crate::game::{Game, GameEvent, Outcome, Pile, Who};
use crate::game::{LogEntry, Shortage};

impl Game {
    pub(in crate::game) fn damage(&mut self, w: Who, amount: i32) {
        if amount <= 0 {
            return;
        }
        let side = self.side_mut(w);
        let from = side.life_points;
        let lp = from - amount;
        side.life_points = lp;
        self.emit(GameEvent::LifeChanged {
            who: w,
            from,
            to: lp,
            paid: false,
        });
        self.note(LogEntry::Damage {
            who: w,
            amount,
            left: lp.max(0),
        });
        self.check_outcome();
        self.gear_on_life_lost(w);
        if w == Who::Enemy && self.outcome.is_none() {
            self.start_last_act_now();
        }
    }

    /// The most life `w` can heal to: its side's `max_life`; a piloted side: what it starts with.
    fn max_life(&self, w: Who) -> i32 {
        if self.piloted(w) {
            self.ai(w).def.life_points
        } else {
            self.side(w).max_life
        }
    }

    /// When this trigger of `c` would do nothing now (a heal at full life, no card to return or hold):
    /// a piloted side doesn't use it.
    pub(in crate::game) fn only_wasted(&self, w: Who, c: CardId, trigger: Trigger) -> bool {
        let effects = self.card(c).effects.iter();
        let mut effects = effects.filter(|e| e.trigger == trigger).peekable();
        effects.peek().is_some() && effects.all(|e| self.wasted(w, &e.action))
    }

    pub(in crate::game) fn wasted(&self, w: Who, a: &Action) -> bool {
        match a {
            Action::GainLife(_) => self.side(w).life_points >= self.max_life(w),
            // A person picks their own target.
            Action::ReturnToHand { zones } => {
                self.piloted(w) && self.hits(w, None, *zones, 1).is_empty()
            }
            Action::DestroyAll { zones } => self.zones_held(w.other(), *zones).is_empty(),
            Action::ReturnBanished => self.side(w).free_monster_zone().is_none(),
            Action::Accord => !self.any_accord_possible(w),
            // Nothing to bring back, or no room. A person may still play it (for its cost).
            Action::SpecialSummonFromGraveyard(f) => {
                self.piloted(w)
                    && (self.side(w).free_monster_zone().is_none()
                        || self.find(w, Pile::Graveyard, f, None).is_none())
            }
            Action::BanishFromDeck(f) if self.piloted(w) => {
                self.banishable_from_pool(w, f).is_empty()
            }
            Action::BanishFromDeck(f) => self.find(w, Pile::Deck, f, None).is_none(),
            Action::SpecialSummonFromDeck(_)
            | Action::SearchDeck(_)
            | Action::SendFromDeckToGraveyard(_)
            | Action::SetFromDeck(_) => self.piloted(w) && self.pool_has_none(w, a),
            Action::BanishFromOwnGraveyard(f) => self.find(w, Pile::Graveyard, f, None).is_none(),
            Action::CannotAttackNextTurn => self.strongest(w.other()).is_none(),
            // The opponent would take the option that does nothing.
            Action::OpponentChooses(list) => list.iter().any(|x| self.wasted(w, x)),
            _ => false,
        }
    }

    /// Recovers life, up to the maximum. Returns how much.
    pub(in crate::game) fn heal(&mut self, w: Who, amount: i32) -> i32 {
        let max = self.max_life(w);
        let side = self.side_mut(w);
        let from = side.life_points;
        let gain = amount.min(max - from);
        if gain <= 0 || self.outcome.is_some() {
            return 0;
        }
        let to = from + gain;
        self.side_mut(w).life_points = to;
        self.emit(GameEvent::LifeChanged {
            who: w,
            from,
            to,
            paid: false,
        });
        gain
    }

    pub(in crate::game) fn check_outcome(&mut self) {
        if self.outcome.is_some() {
            return;
        }
        let outcome = if self.board.player.life_points <= 0 {
            Outcome::Lost
        } else if self.board.enemy.life_points <= 0 {
            Outcome::Won
        } else {
            return;
        };
        self.outcome = Some(outcome);
        self.note(LogEntry::Ended(outcome));
        self.emit(GameEvent::Ended(outcome));
    }

    /// A fatigue counter and its damage (a draw or a banish that finds no card).
    pub(in crate::game) fn fatigue(&mut self, w: Who, why: Shortage) {
        let side = self.side_mut(w);
        side.fatigue += 1;
        let f = side.fatigue;
        self.emit(GameEvent::Fatigue { who: w, count: f });
        let fatigue_damage = self.rules.fatigue_damage;
        self.note(LogEntry::Fatigue { why, count: f });
        self.damage(w, f as i32 * fatigue_damage);
    }
}
