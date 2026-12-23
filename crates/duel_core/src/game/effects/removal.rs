//! Hits, destroying and banishing.

use crate::card::{Action, CardId, Trigger, Zones};
use crate::game::{Exit, Game, Pile, Source, Target, Who, Zone};
use crate::game::{Fate, LogEntry};

impl Game {
    /// The opponent's zones an effect of `w` hits: the player's pick, or the enemy's aim
    /// (highest-ATK monster; face-up spells, the field spell first, before set cards; for "any": a monster, then a set card).
    /// A piloted side's `pick` (a Quick effect's answer aims at the card the event is about) comes first if it can be hit.
    pub(in crate::game) fn hits(
        &self,
        w: Who,
        pick: Option<Target>,
        zones: Zones,
        count: u8,
    ) -> Vec<Zone> {
        if !self.piloted(w) {
            return match pick {
                Some(Target::EnemyMonster(z)) => vec![Zone::Monster(z)],
                Some(Target::EnemySpellTrap(z)) => vec![Zone::SpellTrap(z)],
                Some(Target::EnemyField) => vec![Zone::Field],
                _ => vec![],
            };
        }
        let mut out = self.zones_held(w.other(), zones);
        let aim = match pick {
            Some(Target::EnemyMonster(z)) => Some(Zone::Monster(z)),
            Some(Target::EnemySpellTrap(z)) => Some(Zone::SpellTrap(z)),
            Some(Target::EnemyField) => Some(Zone::Field),
            _ => None,
        };
        if let Some(i) = aim.and_then(|a| out.iter().position(|&z| z == a)) {
            let z = out.remove(i);
            out.insert(0, z);
        }
        out.truncate(usize::from(count));
        out
    }

    /// `side`'s cards in `zones`, the ones an aim takes first leading.
    pub(in crate::game) fn zones_held(&self, side: Who, zones: Zones) -> Vec<Zone> {
        let o = self.side(side);
        let mut monsters: Vec<usize> = (0..self.rules.zones)
            .filter(|&z| o.monsters[z].is_some())
            .collect();
        monsters.sort_by_key(|&z| std::cmp::Reverse(self.atk(side, z)));
        let st = |face_down: bool| -> Vec<usize> {
            (0..self.rules.zones)
                .filter(|&z| {
                    o.spell_traps[z]
                        .as_ref()
                        .is_some_and(|s| s.face_down == face_down)
                })
                .collect()
        };
        let field = o.field_spell.is_some().then_some(Zone::Field);
        let mut out: Vec<Zone> = Vec::new();
        match zones {
            Zones::Monster => out.extend(monsters.iter().map(|&z| Zone::Monster(z))),
            Zones::SpellTrap => {
                out.extend(field);
                out.extend(st(false).into_iter().map(Zone::SpellTrap));
                out.extend(st(true).into_iter().map(Zone::SpellTrap));
            }
            Zones::FaceDown => {
                out.extend(st(true).into_iter().map(Zone::SpellTrap));
                let hidden = monsters.iter().filter(|&&z| self.face_down(side, z));
                out.extend(hidden.map(|&z| Zone::Monster(z)));
            }
            Zones::Any => {
                out.extend(monsters.first().map(|&z| Zone::Monster(z)));
                out.extend(st(true).into_iter().map(Zone::SpellTrap));
                out.extend(field);
                out.extend(st(false).into_iter().map(Zone::SpellTrap));
                out.extend(monsters.iter().skip(1).map(|&z| Zone::Monster(z)));
            }
        }
        out
    }

    pub(in crate::game) fn destroy_zone(&mut self, w: Who, z: Zone) {
        match z {
            Zone::Monster(z) => {
                self.destroy_monster(w, z);
            }
            Zone::SpellTrap(_) | Zone::Field => {
                let c = match z {
                    Zone::SpellTrap(s) => self.remove_spell_trap(w, s, Pile::Graveyard),
                    _ => self.remove_field_spell(w, Pile::Graveyard),
                };
                if let Some(c) = c {
                    self.note(LogEntry::Side {
                        who: w,
                        fate: Fate::Destroyed { banished: false },
                        card: c,
                    });
                }
            }
        }
    }

    pub(in crate::game) fn banish_zone(&mut self, w: Who, z: Zone) {
        let c = match z {
            Zone::Monster(z) => self
                .leave_field(w, z, Exit::To(Pile::Banished))
                .map(|m| m.card),
            Zone::SpellTrap(s) => self.remove_spell_trap(w, s, Pile::Banished),
            Zone::Field => self.remove_field_spell(w, Pile::Banished),
        };
        if let Some(c) = c {
            self.note(LogEntry::Side {
                who: w,
                fate: Fate::Banished,
                card: c,
            });
            self.was_banished(w, c);
        }
    }

    /// Once per turn, another monster of `w` keeps `c`, in `zone`, from being destroyed (`ProtectAllies`).
    fn protected_by_ally(&mut self, w: Who, zone: usize, c: CardId) -> bool {
        let used = &self.side(w).used_once_per_turn;
        let d = self.card(c);
        let protector = self
            .in_force(w, |src, e| match (src, &e.action) {
                (Source::Monster(z, m), Action::ProtectAllies(f))
                    if z != zone && !used.contains(&m.card) && f.matches(d) =>
                {
                    Some(m.card)
                }
                _ => None,
            })
            .next();
        let Some(p) = protector else { return false };
        self.side_mut(w).used_once_per_turn.push(p);
        crate::used::named(&self.reg, p, "Action", "ProtectAllies");
        let card = self.public_name(w, zone);
        self.note(LogEntry::Protects {
            who: w,
            protector: p,
            card,
        });
        true
    }

    /// The replacement effects of `c`, in `zone` (`WouldBeDestroyed`): it loses a material or an equip instead of
    /// being destroyed. Returns true if it did.
    fn replace_destruction(&mut self, w: Who, zone: usize, c: CardId) -> bool {
        let replaces = |f: fn(&Action) -> bool| {
            let mut effects = self.card(c).effects.iter();
            effects.any(|e| e.trigger == Trigger::WouldBeDestroyed && f(&e.action))
        };
        let detaches = replaces(|a| matches!(a, Action::DetachInstead));
        let unequips = replaces(|a| matches!(a, Action::UnequipInstead));
        if detaches && let Some(mat) = self.detach(w, zone) {
            crate::used::applied(&self.reg, c, &Action::DetachInstead);
            self.note(LogEntry::Detaches {
                who: w,
                card: c,
                material: mat,
            });
            return true;
        }
        if unequips
            && let Some(s) = self.weakest_equip(w, zone)
            && let Some(equip) = self.remove_spell_trap(w, s, Pile::Graveyard)
        {
            crate::used::applied(&self.reg, c, &Action::UnequipInstead);
            self.note(LogEntry::Unequips {
                who: w,
                card: c,
                equip,
            });
            return true;
        }
        false
    }

    /// The spell/trap zone of the equip giving the least ATK to `w`'s monster in `zone` (the first one on a tie).
    fn weakest_equip(&self, w: Who, zone: usize) -> Option<usize> {
        let given = |s: usize| -> Option<i32> {
            let st = self.side(w).spell_traps[s].as_ref()?;
            let on = !st.face_down && st.equipped_to == Some(zone);
            let effects = self.card(st.card).effects.iter();
            on.then(|| {
                effects
                    .map(|e| match e.action {
                        Action::EquipAtk(v) => v,
                        _ => 0,
                    })
                    .sum()
            })
        };
        (0..self.rules.zones)
            .filter_map(|s| Some((given(s)?, s)))
            .min()
            .map(|(_, s)| s)
    }

    /// Destroys the monster in `zone` (unless another one protects it, or it loses a material or an equip instead).
    /// Returns true if it left the field.
    pub(in crate::game) fn destroy_monster(&mut self, w: Who, zone: usize) -> bool {
        let Some(m) = &self.side(w).monsters[zone] else {
            return false;
        };
        let c = m.card;
        if self.replace_destruction(w, zone, c) || self.protected_by_ally(w, zone, c) {
            return false;
        }
        self.last_destroyed_atk = self.atk(w, zone);
        let to = self.destroyed_to(w, c);
        let banished = to == Pile::Banished;
        if let Some(m) = self.leave_field(w, zone, Exit::To(to)) {
            self.note(LogEntry::Side {
                who: w,
                fate: Fate::Destroyed { banished },
                card: m.card,
            });
        }
        if !self.piloted(w) {
            self.on_own_monster_destroyed();
            // A set trap of yours that answers it (Curtain Call) gets a window.
            self.open_destroyed_window(c);
        }
        // The enemy's set traps answer the destruction of its own monster at once, by battle or by effect. Example:
        // Sandlash burns (`responses/an_enemy_trap_answers_its_monster_destroyed`).
        if self.piloted(w) {
            self.trap_response(w, Trigger::WhenOwnMonsterDestroyed, None);
            self.ally_triggers(w, zone, Trigger::OnAllyDestroyed);
            self.emerge_after_destruction(w);
        }
        if banished {
            self.was_banished(w, c);
        }
        true
    }
}
