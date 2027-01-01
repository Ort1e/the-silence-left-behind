//! Summoning a monster.

use crate::card::{CardId, CounterSource, Kind, Trigger};
use crate::game::{Fate, LogEntry};
use crate::game::{FieldMonster, Game, How, Occasion, Spot, Who, Zone};

impl Game {
    /// Puts `c`, which comes from `from`, on the field and queues its summon effects (they wait for the
    /// chain to end). Returns its zone. Its battle position comes from the card and the way it comes.
    pub(in crate::game) fn summon(
        &mut self,
        w: Who,
        c: CardId,
        how: How,
        from: Spot,
    ) -> Option<usize> {
        let Some(z) = self.side(w).free_monster_zone() else {
            // No room: the card is lost.
            self.emit_move(w, c, from, Spot::Outside);
            return None;
        };
        if self.card(c).burrow.is_some() && self.piloted(w) {
            self.set_monster(w, z, c, from);
            return Some(z);
        }
        // A Cortege monster is never in defense position.
        let defense = self.card(c).kind != Kind::Cortege
            && (self.card(c).defense_position
                || matches!(how, How::NormalDefense | How::SpecialDefense));
        let mut m = FieldMonster::new(c, !defense);
        m.fresh = true;
        // A normal summon can't change position the turn it is made; a special summon or a tag in can.
        m.position_fixed = matches!(how, How::Normal | How::NormalDefense);
        m.serial = self.next_serial();
        self.side_mut(w).monsters[z] = Some(m);
        self.emit_move(w, c, from, Spot::Monster(z));
        self.focus = Some((w, Zone::Monster(z)));
        self.note(LogEntry::Side {
            who: w,
            fate: Fate::Summoned {
                tag_in: how == How::TagIn,
                defense,
            },
            card: c,
        });
        self.on_own_summon(w, z);
        self.gear_on_summon(w, z);
        self.add_counters(w, CounterSource::OwnSummon);
        // A normal summon is never answered (`responses/an_enemy_trap_on_special_summons_lets_a_normal_one_be`).
        if matches!(how, How::Special | How::SpecialDefense) {
            self.occurs(Occasion::SpecialSummon {
                who: w,
                card: c,
                zone: z,
            });
        }
        if how == How::TagIn {
            self.queue_trigger(w, c, Trigger::TagIn, Some(z));
        }
        self.queue_trigger(w, c, Trigger::OnSummon, Some(z));
        if !self.piloted(w) {
            return Some(z);
        }
        self.ally_triggers(w, z, Trigger::OnAllySummoned);
        Some(z)
    }

    /// True when `w`'s special summon of `card` asks the player for its battle position at resolution:
    /// not a Cortege (never in defense), not one that can only defend.
    pub(in crate::game) fn position_chosen(&self, w: Who, card: CardId) -> bool {
        if self.piloted(w) {
            return false;
        }
        let d = self.card(card);
        d.kind != Kind::Cortege && !d.defense_position
    }
}
