//! What the pools play: summons, spells, tag-outs, effects and attacks.

use crate::card::{CardId, CounterSource, Filter, Kind};
use crate::game::{Deed, Fate, LogEntry};
use crate::game::{Exit, Game, How, Pile, Spot, Who, Zone};

impl Game {
    /// The monster in `zone` returns to the pool and a different one of the current pool tags in (never a vestige).
    pub(in crate::game) fn tag_out(&mut self, w: Who, zone: usize) {
        let Some(m) = self.leave_field(w, zone, Exit::ToPool) else {
            return;
        };
        self.note(LogEntry::Side {
            who: w,
            fate: Fate::TagsOut,
            card: m.card,
        });
        self.add_counters(w, CounterSource::TagOut);
        let list = self.ai(w).def.pools[self.ai(w).pool].monsters.clone();
        let candidates: Vec<CardId> = self
            .pool_ids(w, &list)
            .into_iter()
            .filter(|&c| c != m.card)
            .collect();
        if let Some(c) = self.rng.pick(&candidates) {
            self.summon(w, c, How::TagIn, Spot::Outside);
        }
    }

    pub(in crate::game) fn pool_play_spell(&mut self, w: Who, c: CardId) {
        let kind = self.card(c).kind;
        match kind {
            // Never in a pool (`devtools check`).
            Kind::QuickSpell => {}
            Kind::Spell => self.activate_normal_spell(w, c, Spot::Outside, None),
            Kind::ContinuousSpell => {
                if let Some(z) = self.pool_spell_trap_zone(w, c) {
                    self.note(LogEntry::Card {
                        who: w,
                        deed: Deed::Activate,
                        card: c,
                    });
                    self.focus = Some((w, Zone::SpellTrap(z)));
                    self.place_spell_trap(w, z, c, Spot::Outside);
                    self.emit_activated(w, c, Spot::SpellTrap(z));
                    self.add_placed_link(w, c, z, None);
                }
            }
            Kind::FieldSpell => {
                self.note(LogEntry::Card {
                    who: w,
                    deed: Deed::Activate,
                    card: c,
                });
                self.emit_activated(w, c, Spot::Outside);
                self.add_field_link(w, c);
            }
            Kind::EquipSpell => {
                if let (Some(t), Some(z)) = (self.strongest(w), self.pool_spell_trap_zone(w, c)) {
                    let wearer = self.side(w).monsters[t].as_ref().unwrap().card;
                    self.note(LogEntry::Equips {
                        who: w,
                        equip: c,
                        card: wearer,
                    });
                    self.focus = Some((w, Zone::Monster(t)));
                    self.place_spell_trap(w, z, c, Spot::Outside);
                    self.emit_activated(w, c, Spot::SpellTrap(z));
                    self.add_placed_link(w, c, z, Some(t));
                }
            }
            _ => {}
        }
    }

    /// The turn's summon: a monster of its pool, among those it has the tributes for (as the player: 1 for level 5–6,
    /// 2 for 7+, lowest ATK first). A lone enemy (The Old Stag) summons on an empty field without tributes (its fallen
    /// stag returns), and while its stag lives it may tribute it, one tribute whatever the level, for a higher-level form.
    pub(in crate::game) fn pool_summon(&mut self, w: Who) {
        let lone = self.ai(w).def.lone;
        let field: Vec<usize> = (0..self.rules.zones)
            .filter(|&z| self.side(w).monsters[z].is_some())
            .collect();
        let pool = self.ai(w).def.pools[self.ai(w).pool].monsters.clone();
        let level = |g: &Game, c: CardId| g.card(c).level;
        let held = self.reserved(w, true);
        let mut ids = self.pool_ids(w, &pool);
        ids.extend(held.iter().filter(|c| !ids.contains(c)).collect::<Vec<_>>());
        let mut candidates: Vec<(CardId, usize)> = ids
            .into_iter()
            .filter_map(|c| {
                let need = self.rules.tributes_for(level(self, c));
                if lone {
                    match field.first() {
                        None => Some((c, 0)),
                        Some(&z) => {
                            let now = self.side(w).monsters[z]
                                .as_ref()
                                .map(|m| level(self, m.card));
                            (need > 0 && now.is_some_and(|l| level(self, c) > l)).then_some((c, 1))
                        }
                    }
                } else if need == 0 {
                    self.side(w).free_monster_zone().map(|_| (c, 0))
                } else {
                    (field.len() >= need).then_some((c, need))
                }
            })
            .collect();
        // A searched monster it can summon comes before the pool's others.
        if candidates.iter().any(|(c, _)| held.contains(c)) {
            candidates.retain(|(c, _)| held.contains(c));
        }
        let Some((c, need)) = self.rng.pick(&candidates) else {
            return;
        };
        self.unreserve(w, c);
        let mut tributes = field;
        tributes.sort_by_key(|&z| (self.atk(w, z), z));
        for &z in tributes.iter().take(need) {
            if let Some(m) = self.leave_field(w, z, Exit::To(Pile::Graveyard)) {
                self.note(LogEntry::Side {
                    who: w,
                    fate: Fate::Tributed,
                    card: m.card,
                });
            }
        }
        if self.side(w).free_monster_zone().is_some() {
            self.summon(w, c, How::Normal, Spot::Outside);
        }
    }

    /// What the monster of `w` in zone `z` would attack: the strongest monster it beats, or directly (`Some(None)`)
    /// if the opponent has none.
    pub(in crate::game) fn pool_target(&self, w: Who, z: usize) -> Option<Option<usize>> {
        let d = w.other();
        let a = self.atk(w, z);
        let zones: Vec<usize> = (0..self.rules.zones)
            .filter(|&t| self.side(d).monsters[t].is_some())
            .collect();
        if zones.is_empty() {
            return Some(None);
        }
        zones
            .iter()
            .copied()
            .filter(|&t| self.beaten_by(a, d, t))
            .max_by_key(|&t| self.atk(d, t))
            .map(Some)
    }

    /// True if, with one attacker a turn, a stronger monster of `w` (the first of equals) should be that one.
    fn leaves_the_attack(&self, w: Who, z: usize) -> bool {
        if self.side(w).attack_declared || !self.one_attacker() {
            return false;
        }
        let rank = |z: usize| (self.atk(w, z), std::cmp::Reverse(z));
        (0..self.rules.zones).any(|o| {
            o != z && self.may_attack(w, o) && self.pool_target(w, o).is_some() && rank(o) > rank(z)
        })
    }

    /// The piloted monster of `w` in zone `z` attacks what it can beat, or directly if the
    /// opponent has no monsters.
    pub(in crate::game) fn pool_attack(&mut self, w: Who, z: usize) {
        if !self.battle_phase_allowed() {
            return;
        }
        if !self.may_attack(w, z) || self.leaves_the_attack(w, z) {
            return;
        }
        let Some(target) = self.pool_target(w, z) else {
            return;
        };
        self.side_mut(w).monsters[z].as_mut().unwrap().attacked = true;
        self.battle(w, z, target);
    }

    /// The enemy's swarm: if it controls another matching monster (not the one in `zone`), a
    /// random matching main-deck monster of its current pool is special summoned.
    pub(in crate::game) fn summon_from_pool(&mut self, w: Who, f: &Filter, zone: Option<usize>) {
        if !self.piloted(w) || self.side(w).free_monster_zone().is_none() {
            return;
        }
        let other = (0..self.rules.zones).any(|z| {
            Some(z) != zone
                && self.side(w).monsters[z]
                    .as_ref()
                    .is_some_and(|m| f.matches(self.card(m.card)))
        });
        if !other {
            return;
        }
        let pool = self.ai(w).def.pools[self.ai(w).pool].monsters.clone();
        let candidates: Vec<CardId> = self
            .pool_ids(w, &pool)
            .into_iter()
            .filter(|&c| f.matches(self.card(c)))
            .collect();
        if let Some(c) = self.rng.pick(&candidates) {
            self.summon(w, c, How::Special, Spot::Outside);
        }
    }
}
