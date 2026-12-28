//! Face-up cards that act when you pay or recover life (`OnLifePaid`, `OnLifeRegained`).

use crate::card::{Action, CardId, Trigger};
use crate::game::{FieldSpellTrap, Game, GameEvent, Resolution, Who, Zone};
use crate::game::{LogEntry, Note};

impl Game {
    pub(in crate::game) fn life_triggers(&mut self, w: Who, t: Trigger) {
        if self.piloted(w) {
            return;
        }
        let side = self.side(w);
        let monsters = side.monsters.iter().enumerate().filter_map(|(z, m)| {
            let m = m.as_ref().filter(|m| m.acts())?;
            Some((m.card, Zone::Monster(z)))
        });
        let spell_traps = side.spell_traps.iter().enumerate().filter_map(|(z, st)| {
            let st = st.as_ref().filter(|st| !st.face_down && !st.waiting)?;
            Some((st.card, Zone::SpellTrap(z)))
        });
        let field = side.field_spell.iter().filter(|st| !st.waiting);
        let field = field.map(|st| (st.card, Zone::Field));
        let cards: Vec<(CardId, Zone)> = monsters.chain(spell_traps).chain(field).collect();
        for (c, zone) in cards {
            if self.outcome.is_some() || self.side(w).used_life_triggers.contains(&(c, t)) {
                continue;
            }
            let mut acted = false;
            for e in self.card(c).effects.clone() {
                if e.trigger == t && self.life_allows(w, &e) {
                    acted |= self.life_effect(w, c, zone, &e.action);
                }
            }
            if acted {
                self.side_mut(w).used_life_triggers.push((c, t));
            }
        }
    }

    /// One action of a life trigger of `c` in `zone`. False if it would do nothing (the turn's use is kept).
    fn life_effect(&mut self, w: Who, c: CardId, zone: Zone, a: &Action) -> bool {
        match a {
            Action::SelfAtk(v) => {
                let Zone::Monster(z) = zone else {
                    return false;
                };
                let Some(m) = self.side_mut(w).monsters[z].as_mut() else {
                    return false;
                };
                m.turn_boost += v;
                self.note(LogEntry::About {
                    card: c,
                    note: Note::Gains(*v),
                });
            }
            Action::AddCounter { max } => {
                let Some(st) = self.spell_at(w, zone) else {
                    return false;
                };
                if st.counters >= u32::from(*max) {
                    return false;
                }
                st.counters += 1;
                let count = st.counters;
                self.emit(GameEvent::Counters {
                    who: w,
                    zone,
                    count,
                });
            }
            Action::BurnCounters(v) => {
                let Some(st) = self.spell_at(w, zone).filter(|st| st.counters > 0) else {
                    return false;
                };
                let count = std::mem::take(&mut st.counters);
                self.emit(GameEvent::Counters {
                    who: w,
                    zone,
                    count: 0,
                });
                self.note(LogEntry::About {
                    card: c,
                    note: Note::Burns,
                });
                self.damage(w.other(), v * count as i32);
            }
            other => {
                self.note(LogEntry::About {
                    card: c,
                    note: Note::Acts,
                });
                self.resolve_action(&Resolution::new(w, Some(c), None, None), other);
                return true;
            }
        }
        crate::used::applied(&self.reg, c, a);
        true
    }

    fn spell_at(&mut self, w: Who, zone: Zone) -> Option<&mut FieldSpellTrap> {
        let side = self.side_mut(w);
        match zone {
            Zone::SpellTrap(z) => side.spell_traps[z].as_mut(),
            Zone::Field => side.field_spell.as_mut(),
            Zone::Monster(_) => None,
        }
    }
}
