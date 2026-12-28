//! Taking tempo: returning cards to the hand, and keeping monsters from attacking.

use crate::card::{CardId, CounterSource};
use crate::game::{Back, LogEntry, Note, Public};
use crate::game::{Exit, Game, Pile, Who, Zone};

impl Game {
    /// `w` returns the opponent's card in `z`: to the hand, a Vestige to the extra
    /// deck, a piloted side's card to its pool.
    pub(in crate::game) fn return_to_hand(&mut self, w: Who, z: Zone) {
        let o = w.other();
        let Some(c) = self.card_in(o, z) else { return };
        let name = match z {
            Zone::Monster(m) => self.public_name(o, m),
            _ => Public::Card(c),
        };
        let extra = self.card(c).kind.is_vestige();
        let to = if extra { Pile::Extra } else { Pile::Hand };
        let place = match (self.piloted(o), extra) {
            (true, _) => Back::Pool,
            (false, true) => Back::Extra,
            (false, false) => Back::Hand,
        };
        self.note(LogEntry::Returns {
            who: o,
            card: name,
            to: place,
        });
        match z {
            Zone::Monster(m) => {
                let exit = if self.piloted(o) {
                    Exit::ToPool
                } else {
                    Exit::To(to)
                };
                self.leave_field(o, m, exit);
            }
            Zone::SpellTrap(s) if self.piloted(o) => self.spell_to_pool(o, Some(s)),
            Zone::Field if self.piloted(o) => self.spell_to_pool(o, None),
            Zone::SpellTrap(s) => {
                self.remove_spell_trap(o, s, Pile::Hand);
            }
            Zone::Field => {
                self.remove_field_spell(o, Pile::Hand);
            }
        }
        self.add_counters(w, CounterSource::Returned);
    }

    fn card_in(&self, w: Who, z: Zone) -> Option<CardId> {
        let side = self.side(w);
        match z {
            Zone::Monster(z) => side.monsters[z].as_ref().map(|m| m.card),
            Zone::SpellTrap(z) => side.spell_traps[z].as_ref().map(|s| s.card),
            Zone::Field => side.field_spell.as_ref().map(|s| s.card),
        }
    }

    /// The zone of `w`'s face-up monster with the highest ATK.
    pub(in crate::game) fn strongest(&self, w: Who) -> Option<usize> {
        (0..self.rules.zones)
            .filter(|&z| self.side(w).monsters[z].is_some() && !self.face_down(w, z))
            .max_by_key(|&z| self.atk(w, z))
    }

    /// `w`'s highest-ATK monster can't attack in `w`'s next turn.
    pub(in crate::game) fn hold_strongest(&mut self, w: Who) {
        if let Some(z) = self.strongest(w) {
            self.hold(w, z, false, 1);
        }
    }

    /// `w`'s monster in zone `z` can't attack in `w`'s next `turns` turns, and this turn too if `this_turn`.
    pub(in crate::game) fn hold(&mut self, w: Who, z: usize, this_turn: bool, turns: u8) {
        let name = self.public_name(w, z);
        let m = self.side_mut(w).monsters[z].as_mut();
        let Some(m) = m.filter(|m| !m.face_down) else {
            return;
        };
        m.cannot_attack_next = m.cannot_attack_next.max(turns);
        m.cannot_attack |= this_turn;
        self.note(LogEntry::Held {
            card: name,
            this_turn,
            turns,
        });
    }

    /// Halves the ATK of `w`'s monster in zone `z` (from its current base, not its boosts).
    pub(in crate::game) fn halve_atk(&mut self, w: Who, z: usize) {
        let m = self.side(w).monsters[z].as_ref();
        let Some(m) = m.filter(|m| !m.face_down) else {
            return;
        };
        let (c, base) = (m.card, m.atk_override.unwrap_or(self.card(m.card).atk));
        if let Some(m) = self.side_mut(w).monsters[z].as_mut() {
            m.atk_override = Some(base / 2);
        }
        self.note(LogEntry::About {
            card: c,
            note: Note::AtkHalved,
        });
    }
}
