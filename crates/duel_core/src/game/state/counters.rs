//! Counters on counter spells, and once-per-fight marks.

use crate::card::{Action, CardId, CounterSource};
use crate::game::{Game, GameEvent, Who, Zone};

impl Game {
    /// `w`'s face-up counter spells counting `source` gain a counter (up to their max).
    pub(in crate::game) fn add_counters(&mut self, w: Who, source: CounterSource) {
        let reg = &self.reg;
        let side = match w {
            Who::Player => &mut self.board.player,
            Who::Enemy => &mut self.board.enemy,
        };
        let mut changed: Vec<(Zone, u32)> = Vec::new();
        let spell_traps = side.spell_traps.iter_mut().enumerate();
        let spells = spell_traps
            .map(|(z, st)| (Zone::SpellTrap(z), st))
            .chain(std::iter::once((Zone::Field, &mut side.field_spell)));
        for (zone, st) in spells {
            let Some(st) = st.as_mut().filter(|st| !st.face_down) else {
                continue;
            };
            for e in &reg.get(st.card).effects {
                if let Action::CounterBoost {
                    max_counters, on, ..
                } = e.action
                    && on == source
                    && max_counters.is_none_or(|m| st.counters < u32::from(m))
                {
                    st.counters += 1;
                    changed.push((zone, st.counters));
                    crate::used::applied(reg, st.card, &e.action);
                }
            }
        }
        for (zone, count) in changed {
            self.emit(GameEvent::Counters {
                who: w,
                zone,
                count,
            });
        }
    }

    pub(in crate::game) fn mark_once_per_fight(&mut self, w: Who, c: CardId) {
        if self.card(c).once_per_fight() {
            self.side_mut(w).used_once_per_fight.push(c);
        }
    }

    /// True if this card's once-per-fight effect was already used by `w`.
    pub(in crate::game) fn spent(&self, w: Who, c: CardId) -> bool {
        self.side(w).used_once_per_fight.contains(&c)
    }
}
