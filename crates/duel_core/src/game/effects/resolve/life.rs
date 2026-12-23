//! Life point actions: burn and healing.

use crate::card::Trigger;
use crate::game::LogEntry;
use crate::game::{Game, Who};

impl Game {
    /// `BurnIfOpponentNoMonsters`: `v` damage to the opponent if they control no monster.
    pub(super) fn burn_if_no_monsters(&mut self, w: Who, v: i32) {
        if !self.side(w.other()).has_monsters() {
            self.damage(w.other(), v);
        }
    }

    /// `GainLife`: `w` recovers up to `v` LP; any gain sets off the life-regained triggers.
    pub(super) fn gain_life(&mut self, w: Who, v: i32) {
        let gain = self.heal(w, v);
        if gain > 0 {
            self.note(LogEntry::Recovers { who: w, gain });
            self.life_triggers(w, Trigger::OnLifeRegained);
        }
    }
}
