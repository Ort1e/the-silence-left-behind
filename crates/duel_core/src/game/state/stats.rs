//! ATK and DEF, with every bonus, and what a card's or an equip's effects hold.

use crate::card::{Action, CardDef, CardId, Filter, Trigger};
use crate::game::{Cause, FieldMonster, Game, Source, Who};

impl Game {
    /// Current ATK of a monster, including continuous, equip and counter bonuses.
    pub fn atk(&self, w: Who, zone: usize) -> i32 {
        let Some(m) = &self.side(w).monsters[zone] else {
            return 0;
        };
        let mut atk = self.card(m.card).atk;
        self.atk_changes(w, zone, &mut |_, v| atk += v);
        // Face-down, nothing affects it: its printed ATK.
        if m.face_down { atk } else { atk.max(0) }
    }

    /// Every change to the printed ATK of the monster, with where it comes from. None while it is face-down.
    pub(in crate::game) fn atk_changes(&self, w: Who, zone: usize, f: &mut dyn FnMut(Cause, i32)) {
        let side = self.side(w);
        let Some(m) = side.monsters[zone].as_ref().filter(|m| !m.face_down) else {
            return;
        };
        let def = self.card(m.card);
        if let Some(set) = m.atk_override {
            f(Cause::Changed, set - def.atk);
        }
        if m.atk_lost != 0 {
            f(Cause::Relics, -m.atk_lost);
        }
        if m.turn_boost != 0 {
            f(Cause::ThisTurn, m.turn_boost);
        }
        for (filter, v) in side.turn_boosts.iter().skip(m.lost_boosts) {
            if filter.matches(def) {
                f(Cause::ThisTurn, *v);
            }
        }
        let boosts = self.in_force(w, |src, e| {
            let amount = match (src, &e.action) {
                (Source::Spell(_), Action::BoostAtk { filter, amount }) if filter.matches(def) => {
                    Some(*amount)
                }
                (Source::Spell(st), Action::EquipAtk(v)) if st.equipped_to == Some(zone) => {
                    Some(*v)
                }
                (
                    Source::Spell(st),
                    Action::CounterBoost {
                        filter,
                        per_counter,
                        ..
                    },
                ) if filter.matches(def) => Some(per_counter * st.counters as i32),
                (Source::Spell(_), Action::BoostPerAlly { filter, amount })
                    if filter.matches(def) =>
                {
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
            };
            Some((src.card(), amount?))
        });
        for (card, v) in boosts {
            f(Cause::Card(card), v);
        }
        // The spells of either side that boost every matching monster on the field.
        for w in [Who::Player, Who::Enemy] {
            let all = self.in_force(w, |src, e| match (src, &e.action) {
                (Source::Spell(_), Action::BoostAllAtk { filter, amount })
                    if filter.matches(def) =>
                {
                    Some((src.card(), *amount))
                }
                _ => None,
            });
            for (card, v) in all {
                f(Cause::Card(card), v);
            }
        }
        self.side_changes(w, def, f);
    }

    /// The changes that come from no card: the enemy's looped pools and rank, the side's relics.
    fn side_changes(&self, w: Who, def: &CardDef, f: &mut dyn FnMut(Cause, i32)) {
        let cycles = self.cycle_boost(w);
        if cycles != 0 {
            f(Cause::Cycle, cycles);
        }
        if w == Who::Enemy && self.enemy_ai.rank_attack != 0 {
            f(Cause::Rank, self.enemy_ai.rank_attack);
        }
        let relics = self.relic_atk(w, def);
        if relics != 0 {
            f(Cause::Relics, relics);
        }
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
        let Some(m) = &self.side(w).monsters[zone] else {
            return 0;
        };
        let mut def = self.card(m.card).def;
        self.def_changes(w, zone, &mut |_, v| def += v);
        if m.face_down { def } else { def.max(0) }
    }

    /// The same as `atk_changes`, for DEF.
    pub(in crate::game) fn def_changes(&self, w: Who, zone: usize, f: &mut dyn FnMut(Cause, i32)) {
        let side = self.side(w);
        let Some(m) = side.monsters[zone].as_ref().filter(|m| !m.face_down) else {
            return;
        };
        let card = self.card(m.card);
        if let Some(set) = m.def_override {
            f(Cause::Changed, set - card.def);
        }
        let boosts = self.in_force(w, |src, e| match (src, &e.action) {
            (Source::Monster(z, _), _) if z == zone => None,
            (_, Action::BoostDef { filter, amount }) if filter.matches(card) => {
                Some((src.card(), *amount))
            }
            _ => None,
        });
        for (from, v) in boosts {
            f(Cause::Card(from), v);
        }
    }

    /// True if one of the card's effects has an action matching `f`.
    pub(in crate::game) fn has_effect(&self, c: CardId, f: impl Fn(&Action) -> bool) -> bool {
        let found = self.card(c).effects.iter().find(|e| f(&e.action));
        if let Some(e) = found {
            crate::used::applied(&self.reg, c, &e.action);
        }
        found.is_some()
    }

    pub(in crate::game) fn monster_acts(&self, w: Who, zone: usize) -> bool {
        let m = self.side(w).monsters[zone].as_ref();
        m.is_some_and(FieldMonster::acts)
    }

    /// True if an effect of `w`'s monster in `zone` works and has an action matching `f`.
    pub(in crate::game) fn monster_has(
        &self,
        w: Who,
        zone: usize,
        f: impl Fn(&Action) -> bool,
    ) -> bool {
        let m = self.side(w).monsters[zone].as_ref();
        m.is_some_and(|m| m.acts() && self.has_effect(m.card, f))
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
