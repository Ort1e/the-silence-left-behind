//! ATK and DEF, with every bonus, and what a card's or an equip's effects hold.

use crate::card::{Action, CardId, Filter, Trigger};
use crate::game::{FieldMonster, Game, Source, Who};

impl Game {
    /// Current ATK of a monster, including continuous, equip and counter bonuses.
    pub fn atk(&self, w: Who, zone: usize) -> i32 {
        let side = self.side(w);
        let Some(m) = &side.monsters[zone] else {
            return 0;
        };
        let def = self.card(m.card);
        let mut atk = m.atk_override.unwrap_or(def.atk) + m.turn_boost;
        for (f, v) in &side.turn_boosts {
            if f.matches(def) {
                atk += v;
            }
        }
        let boosts = self.in_force(w, |src, e| match (src, &e.action) {
            (Source::Spell(_), Action::BoostAtk { filter, amount }) if filter.matches(def) => {
                Some(*amount)
            }
            (Source::Spell(st), Action::EquipAtk(v)) if st.equipped_to == Some(zone) => Some(*v),
            (
                Source::Spell(st),
                Action::CounterBoost {
                    filter,
                    per_counter,
                    ..
                },
            ) if filter.matches(def) => Some(per_counter * st.counters as i32),
            (Source::Spell(_), Action::BoostPerAlly { filter, amount }) if filter.matches(def) => {
                Some(amount * self.allies(w, zone, filter).count() as i32)
            }
            (Source::Monster(z, _), Action::BoostAtk { filter, amount })
                if z != zone && filter.matches(def) =>
            {
                Some(*amount)
            }
            (Source::Monster(z, _), Action::BoostPerAlly { filter, amount }) if z == zone => {
                Some(amount * self.allies(w, zone, filter).count() as i32)
            }
            (Source::Monster(z, _), Action::SelfAtk(v))
                if z == zone && e.trigger == Trigger::Continuous && self.life_allows(w, e) =>
            {
                Some(*v)
            }
            _ => None,
        });
        atk += boosts.sum::<i32>();
        // The spells of either side that boost every matching monster on the field.
        for w in [Who::Player, Who::Enemy] {
            atk += self
                .in_force(w, |src, e| match (src, &e.action) {
                    (Source::Spell(_), Action::BoostAllAtk { filter, amount })
                        if filter.matches(def) =>
                    {
                        Some(*amount)
                    }
                    _ => None,
                })
                .sum::<i32>();
        }
        (atk + self.cycle_boost(w)).max(0)
    }

    /// The other face-up monsters of `w` that match.
    pub(in crate::game) fn allies(
        &self,
        w: Who,
        zone: usize,
        f: &Filter,
    ) -> impl Iterator<Item = &FieldMonster> {
        self.side(w)
            .monsters
            .iter()
            .enumerate()
            .filter(move |&(z, _)| z != zone)
            .filter_map(|(_, m)| m.as_ref())
            .filter(move |m| !m.face_down && f.matches(self.card(m.card)))
    }

    /// Current DEF of a monster, including the continuous bonuses of its side's spells and other monsters.
    pub fn def(&self, w: Who, zone: usize) -> i32 {
        let side = self.side(w);
        let Some(m) = &side.monsters[zone] else {
            return 0;
        };
        let card = self.card(m.card);
        let boosts = self.in_force(w, |src, e| match (src, &e.action) {
            (Source::Monster(z, _), _) if z == zone => None,
            (_, Action::BoostDef { filter, amount }) if filter.matches(card) => Some(*amount),
            _ => None,
        });
        let def = m.def_override.unwrap_or(card.def) + boosts.sum::<i32>();
        def.max(0)
    }

    /// True if one of the card's effects has an action matching `f`.
    pub(in crate::game) fn has_effect(&self, c: CardId, f: impl Fn(&Action) -> bool) -> bool {
        let found = self.card(c).effects.iter().find(|e| f(&e.action));
        if let Some(e) = found {
            crate::used::applied(&self.reg, c, &e.action);
        }
        found.is_some()
    }

    /// True if a face-up equip on `w`'s monster in `zone` has an action matching `f`.
    pub(in crate::game) fn equip_has(
        &self,
        w: Who,
        zone: usize,
        f: impl Fn(&Action) -> bool,
    ) -> bool {
        let mut found = self.in_force(w, |src, e| match src {
            Source::Spell(st) if st.equipped_to == Some(zone) && f(&e.action) => Some(()),
            _ => None,
        });
        found.next().is_some()
    }

    /// The end of a turn: the ATK given for this turn is gone.
    pub(in crate::game) fn clear_monster_boosts(&mut self) {
        let (you, it) = (
            &mut self.board.player.monsters,
            &mut self.board.enemy.monsters,
        );
        for m in you.iter_mut().chain(it.iter_mut()).flatten() {
            m.turn_boost = 0;
        }
    }
}
