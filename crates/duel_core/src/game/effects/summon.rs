//! Summoning a monster.

use crate::card::{CardId, CounterSource, Kind, Trigger};
use crate::game::{Fate, LogEntry};
use crate::game::{FieldMonster, Game, How, QueuedStep, Spot, Who, Zone};

impl Game {
    /// Puts `c`, which comes from `from`, on the field and queues its summon effects (yours wait for your answer once the
    /// current resolution ends, the enemy's wait in the step queue). Returns its zone.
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
            && (self.card(c).defense_position || how == How::NormalDefense);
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
        if !self.piloted(w) {
            self.on_own_summon(z);
        }
        self.add_counters(w, CounterSource::OwnSummon);
        if self.piloted(w) && self.piloted(w.other()) && how == How::Special {
            self.trap_response(w.other(), Trigger::WhenOpponentSpecialSummons, Some(z));
            if self.still_at(w, c, Some(z)) {
                self.quick_response(w.other(), Some(z));
            }
        }
        if !self.piloted(w) {
            // The enemy's set traps answer your special summon at once, never a normal one. Example: Oathbind
            // (`responses/an_enemy_trap_on_special_summons_lets_a_normal_one_be`).
            // Then its Quick effect, aimed at the summoned monster
            // (`responses/an_enemy_quick_effect_answers_a_special_summon`).
            if how == How::Special {
                self.trap_response(w.other(), Trigger::WhenOpponentSpecialSummons, Some(z));
                if self.still_at(w, c, Some(z)) {
                    self.quick_response(w.other(), Some(z));
                }
            }
            self.queue_trigger(c, Trigger::OnSummon, z);
            return Some(z);
        }
        // You can answer an enemy special summon before its monster's own effects (Shut Gate), never a normal one.
        if how == How::Special && !self.piloted(w.other()) {
            self.open_special_summon_window(c, z);
        }
        // Enemy monster effects wait in the queue, so the player can answer them.
        let tag_in = how == How::TagIn;
        let triggers = if tag_in {
            vec![Trigger::TagIn, Trigger::OnSummon]
        } else {
            vec![Trigger::OnSummon]
        };
        for trigger in triggers {
            if self.card(c).effects.iter().any(|e| e.trigger == trigger) {
                self.queue.steps.push_front(QueuedStep::Effect {
                    who: w,
                    card: c,
                    trigger,
                    zone: Some(z),
                });
            }
        }
        self.ally_triggers(w, z, Trigger::OnAllySummoned);
        Some(z)
    }
}
