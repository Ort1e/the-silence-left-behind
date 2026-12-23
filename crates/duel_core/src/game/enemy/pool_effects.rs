//! What the pools play: summons, spells, tag-outs, effects and attacks.

use crate::card::{CardId, CounterSource, Filter, Kind, Trigger};
use crate::game::{Assault, Exit, Game, How, Pile, Resolution, Spot, Who, Window, Zone};
use crate::game::{Deed, Fate, LogEntry};

impl Game {
    /// The monster in `zone` returns to the pool and a different one tags in (never a vestige).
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
        let ai = self.ai(w);
        let pool = ai
            .def
            .rotation
            .at(ai.turns, ai.acts_passed, ai.pool_turns)
            .0;
        let list = self.ai(w).def.pools[pool].monsters.clone();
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
                }
            }
            Kind::FieldSpell => {
                self.note(LogEntry::Card {
                    who: w,
                    deed: Deed::Activate,
                    card: c,
                });
                self.focus = Some((w, Zone::Field));
                self.place_field_spell(w, c, Spot::Outside);
                self.emit_activated(w, c, Spot::Field);
                // Enemy only: a field spell can also act once, as it comes into play (The Tragedy's finale).
                if self
                    .card(c)
                    .effects
                    .iter()
                    .any(|e| e.trigger == Trigger::OnActivate)
                {
                    self.resolve_trigger(
                        Trigger::OnActivate,
                        Resolution::new(w, Some(c), None, None),
                    );
                }
            }
            Kind::EquipSpell => {
                let target = (0..self.rules.zones)
                    .filter(|&z| self.side(w).monsters[z].is_some() && !self.face_down(w, z))
                    .max_by_key(|&z| self.atk(w, z));
                if let (Some(t), Some(z)) = (target, self.pool_spell_trap_zone(w, c)) {
                    let wearer = self.side(w).monsters[t].as_ref().unwrap().card;
                    self.note(LogEntry::Equips {
                        who: w,
                        equip: c,
                        card: wearer,
                    });
                    self.focus = Some((w, Zone::Monster(t)));
                    self.place_spell_trap(w, z, c, Spot::Outside);
                    self.emit_activated(w, c, Spot::SpellTrap(z));
                    self.equip(w, z, t);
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

    /// Resolves a piloted side's monster effect, if the monster is still where it was (no zone: banished).
    pub(in crate::game) fn resolve_pool_effect(
        &mut self,
        w: Who,
        card: CardId,
        trigger: Trigger,
        zone: Option<usize>,
    ) {
        // A spell played from the hand is not on the field.
        let milled = trigger == Trigger::WhenMilled && self.side(w).graveyard.contains(&card);
        if trigger == Trigger::OnActivate || milled || self.still_at(w, card, zone) {
            self.resolve_trigger(trigger, Resolution::new(w, Some(card), None, zone));
        }
    }

    /// What the monster of `w` in zone `z` would attack: the strongest monster it beats, or directly (`Some(None)`)
    /// if the opponent has none.
    fn pool_target(&self, w: Who, z: usize) -> Option<Option<usize>> {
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
            .filter(|&t| {
                let m = self.side(d).monsters[t].as_ref().unwrap();
                a > if m.attack_position {
                    self.atk(d, t)
                } else {
                    self.def(d, t)
                }
            })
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
        let d = w.other();
        if !self.may_attack(w, z) || self.leaves_the_attack(w, z) {
            return;
        }
        let Some(target) = self.pool_target(w, z) else {
            return;
        };
        self.side_mut(w).monsters[z].as_mut().unwrap().attacked = true;
        self.declare_attack(w, z, target);
        self.pay_attack_toll(w);
        if self.outcome.is_some() {
            return;
        }
        if self.when_attacked(w, z, target) || self.block_attack(d) {
            return;
        }
        if self.piloted(d) {
            // Nobody to answer in a window: the defender's traps fire by themselves.
            let (negated, protected) = self.trap_response(d, Trigger::WhenEnemyAttacks, target);
            if !negated && !self.attack_changed(w, z, target) {
                self.quick_response(d, Some(z));
            }
            let attack = Assault {
                who: w,
                zone: z,
                target,
            };
            self.resolve_battle(attack, negated, protected);
            return;
        }
        let win = Window::Attack {
            attacker: z,
            target,
        };
        if self.has_responses(&win) {
            self.queue.window = Some(win);
        } else {
            let attack = Assault {
                who: w,
                zone: z,
                target,
            };
            self.resolve_battle(attack, false, false);
        }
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
