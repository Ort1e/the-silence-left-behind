//! Paying life, and whether an effect's cost can be paid.

use crate::card::{CardId, Trigger};
use crate::game::LogEntry;
use crate::game::{Game, GameEvent, Who};

impl Game {
    /// Paying never ends the fight: some life is left.
    pub(in crate::game) fn life_payable(&self, w: Who, n: i32) -> bool {
        self.side(w).life_points > n
    }

    /// Not damage: nothing that answers damage sees it.
    pub(in crate::game) fn pay_life(&mut self, w: Who, n: i32) {
        let from = self.side(w).life_points;
        let to = from - n;
        self.side_mut(w).life_points = to;
        self.emit(GameEvent::LifeChanged {
            who: w,
            from,
            to,
            paid: true,
        });
        self.note(LogEntry::LifePaid {
            who: w,
            amount: n,
            left: to,
        });
        self.life_triggers(w, Trigger::OnLifePaid);
        self.on_life_paid(w);
        self.gear_on_life_lost(w);
    }

    /// True if `card`'s effects with this trigger cost nothing, or `w` can pay.
    pub(in crate::game) fn effect_payable(&self, w: Who, card: CardId, trigger: Trigger) -> bool {
        self.effect_cost(card, trigger)
            .is_none_or(|c| self.cost_payable(w, c, Some(card)))
    }
}
