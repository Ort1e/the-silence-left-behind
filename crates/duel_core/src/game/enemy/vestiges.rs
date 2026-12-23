//! A piloted side's Vestiges: Accord, Cortege and Effigy summons from the monsters on its field,
//! Amalgam summons from a spell. The materials go to the graveyard, but an Effigy's stay attached to it.

use crate::card::{Action, CardId, Filter, Kind};
use crate::game::effects::combinations;
use crate::game::{Deed, Fate, LogEntry};
use crate::game::{Exit, Game, How, Pile, Spot, Who};

/// What an Amalgam summon uses: zones of the field, and cards drawn from the pool.
struct AmalgamMaterials {
    zones: Vec<usize>,
    /// Pool cards that can complete it, and how many are needed.
    pool: Vec<CardId>,
    from_pool: usize,
}

impl Game {
    /// The current pool's vestiges of this kind that `w` doesn't have on the field.
    pub(in crate::game) fn vestiges(&self, w: Who, kind: Kind) -> Vec<CardId> {
        let list = &self.ai(w).def.pools[self.ai(w).pool].vestiges;
        let mut ids = self.pool_ids(w, list);
        ids.retain(|&c| self.card(c).kind == kind);
        ids
    }

    /// Zones of the monsters `w` can use as materials: face-up, from the main deck, matching the
    /// filter. Lowest ATK first.
    fn material_zones(&self, w: Who, f: &Filter) -> Vec<usize> {
        let mut zones: Vec<usize> = (0..self.rules.zones)
            .filter(|&z| {
                self.side(w).monsters[z].as_ref().is_some_and(|m| {
                    let d = self.card(m.card);
                    !m.face_down && !d.kind.is_vestige() && f.matches(d)
                })
            })
            .collect();
        zones.sort_by_key(|&z| self.atk(w, z));
        zones
    }

    /// True if any Accord of `w`'s vestiges can be summoned now (its materials on the field).
    pub(in crate::game) fn any_accord_possible(&self, w: Who) -> bool {
        self.vestiges(w, Kind::Accord)
            .iter()
            .any(|&c| self.accord_zones(w, c).is_some())
    }

    /// The cheapest materials (lowest total ATK) for this Accord monster, if the levels are there.
    fn accord_zones(&self, w: Who, accord: CardId) -> Option<Vec<usize>> {
        let m = self.card(accord).materials.as_ref()?;
        let mut zones = self.material_zones(w, &m.filter);
        zones.sort_unstable();
        (2..=zones.len())
            .flat_map(|k| combinations(&zones, k))
            .filter(|combo| {
                let cards: Vec<CardId> = combo
                    .iter()
                    .filter_map(|&z| self.side(w).monsters[z].as_ref().map(|m| m.card))
                    .collect();
                self.accord_materials_ok(&cards, accord)
            })
            .min_by_key(|combo| combo.iter().map(|&z| self.atk(w, z)).sum::<i32>())
    }

    /// After the turn's normal summon: the highest-ATK Accord monster whose levels are on the field.
    pub(in crate::game) fn pool_accord(&mut self, w: Who) {
        let mut accords = self.vestiges(w, Kind::Accord);
        accords.sort_by_key(|&c| std::cmp::Reverse(self.card(c).atk));
        let found = accords
            .into_iter()
            .find_map(|c| Some((c, self.accord_zones(w, c)?)));
        let Some((c, zones)) = found else {
            return;
        };
        self.send_materials(w, &zones);
        self.note(LogEntry::Card {
            who: w,
            deed: Deed::AccordSummon,
            card: c,
        });
        self.summon(w, c, How::Special, Spot::Outside);
    }

    /// The lowest-ATK materials (fewest first on a tie) for this Cortege monster, if they are on the field. A Cortege
    /// on the field can be a material too, counting as its rating.
    fn cortege_zones(&self, w: Who, cortege: CardId) -> Option<Vec<usize>> {
        let m = self.card(cortege).materials.as_ref()?;
        let mut zones: Vec<usize> = (0..self.rules.zones)
            .filter(|&z| {
                self.side(w).monsters[z].as_ref().is_some_and(|x| {
                    let d = self.card(x.card);
                    !x.face_down && (!d.kind.is_vestige() || d.kind == Kind::Cortege)
                })
            })
            .collect();
        zones.sort_unstable();
        (1..=zones.len().min(usize::from(m.count)))
            .flat_map(|k| combinations(&zones, k))
            .filter(|combo| {
                let cards: Vec<CardId> = combo
                    .iter()
                    .filter_map(|&z| self.side(w).monsters[z].as_ref().map(|x| x.card))
                    .collect();
                self.cortege_materials_ok(&cards, m)
            })
            .min_by_key(|combo| combo.iter().map(|&z| self.atk(w, z)).sum::<i32>())
    }

    /// After the turn's normal summon and its Accord: the highest-ATK Cortege monster whose materials are on the field.
    pub(in crate::game) fn pool_cortege(&mut self, w: Who) {
        let mut corteges = self.vestiges(w, Kind::Cortege);
        corteges.sort_by_key(|&c| std::cmp::Reverse(self.card(c).atk));
        let found = corteges
            .into_iter()
            .find_map(|c| Some((c, self.cortege_zones(w, c)?)));
        let Some((c, zones)) = found else {
            return;
        };
        self.send_materials(w, &zones);
        self.note(LogEntry::Card {
            who: w,
            deed: Deed::CortegeSummon,
            card: c,
        });
        self.summon(w, c, How::Special, Spot::Outside);
    }

    /// The materials with the lowest total ATK for this Effigy monster, if they are on the field: the rule of the
    /// player's Effigy summon. A Cortege on the field can be a material (the `or` set).
    fn effigy_zones(&self, w: Who, effigy: CardId) -> Option<Vec<usize>> {
        let m = self.card(effigy).materials.as_ref()?;
        let mut zones: Vec<usize> = (0..self.rules.zones)
            .filter(|&z| {
                self.side(w).monsters[z].as_ref().is_some_and(|x| {
                    let d = self.card(x.card);
                    !x.face_down && (!d.kind.is_vestige() || d.kind == Kind::Cortege)
                })
            })
            .collect();
        zones.sort_unstable();
        let sizes = std::iter::once(m.count).chain(m.or.as_ref().map(|o| o.count));
        sizes
            .flat_map(|k| combinations(&zones, usize::from(k)))
            .filter(|combo| {
                let cards: Vec<CardId> = combo
                    .iter()
                    .filter_map(|&z| self.side(w).monsters[z].as_ref().map(|x| x.card))
                    .collect();
                self.effigy_materials_ok(&cards, m)
            })
            .min_by_key(|combo| combo.iter().map(|&z| self.atk(w, z)).sum::<i32>())
    }

    /// After the turn's Cortege summon: the highest-ATK Effigy monster whose materials are on the field. They stay
    /// attached to it, as the player's Effigy summon does.
    pub(in crate::game) fn pool_effigy(&mut self, w: Who) {
        let mut effigies = self.vestiges(w, Kind::Effigy);
        effigies.sort_by_key(|&c| std::cmp::Reverse(self.card(c).atk));
        let found = effigies
            .into_iter()
            .find_map(|c| Some((c, self.effigy_zones(w, c)?)));
        let Some((c, zones)) = found else {
            return;
        };
        let mut mats = Vec::new();
        for z in zones {
            if let Some(m) = self.leave_field(w, z, Exit::AsMaterial) {
                self.note(LogEntry::Side {
                    who: w,
                    fate: Fate::UsedAsMaterial,
                    card: m.card,
                });
                mats.push(m.card);
            }
        }
        self.note(LogEntry::Card {
            who: w,
            deed: Deed::EffigySummon,
            card: c,
        });
        let zone = self.summon(w, c, How::Special, Spot::Outside);
        for m in mats {
            if !zone.is_some_and(|z| self.attach(w, z, m, Spot::Played)) {
                self.land(w, m, Spot::Played, Pile::Graveyard);
            }
        }
    }

    /// The lowest-ATK materials, one of which was on the field before this turn.
    fn amalgam_materials(&self, w: Who, amalgam: CardId) -> Option<AmalgamMaterials> {
        let m = self.card(amalgam).materials.as_ref()?;
        let count = usize::from(m.count);
        let mut zones = self.material_zones(w, &m.filter);
        let fresh = |&z: &usize| self.side(w).monsters[z].as_ref().is_some_and(|m| m.fresh);
        // The first one that was there comes first, then the others by ATK.
        let there = zones.iter().position(|z| !fresh(z))?;
        let first = zones.remove(there);
        zones.insert(0, first);
        zones.truncate(count);
        let from_pool = count - zones.len();
        let list = &self.ai(w).def.pools[self.ai(w).pool].monsters;
        let mut pool = self.pool_ids(w, list);
        pool.retain(|&c| m.filter.matches(self.card(c)));
        (pool.len() >= from_pool).then_some(AmalgamMaterials {
            zones,
            pool,
            from_pool,
        })
    }

    /// The Amalgam monsters `w` has the materials for.
    fn possible_amalgams(&self, w: Who) -> Vec<CardId> {
        let mut amalgams = self.vestiges(w, Kind::Amalgam);
        amalgams.retain(|&c| self.amalgam_materials(w, c).is_some());
        amalgams
    }

    /// An amalgam spell with nothing to amalgamate: the enemy doesn't play it.
    pub(in crate::game) fn useless_amalgam(&self, w: Who, c: CardId) -> bool {
        self.has_effect(c, |a| matches!(a, Action::AmalgamSummon))
            && self.possible_amalgams(w).is_empty()
    }

    /// Amalgam summons a random possible Amalgam monster.
    pub(in crate::game) fn pool_amalgam(&mut self, w: Who) {
        if !self.piloted(w) {
            return;
        }
        let amalgams = self.possible_amalgams(w);
        let Some(c) = self.rng.pick(&amalgams) else {
            return;
        };
        let Some(mut m) = self.amalgam_materials(w, c) else {
            return;
        };
        self.send_materials(w, &m.zones);
        for _ in 0..m.from_pool {
            let Some(x) = self.rng.pick(&m.pool) else {
                break;
            };
            m.pool.retain(|&p| p != x);
            self.land(w, x, Spot::Outside, Pile::Graveyard);
            self.note(LogEntry::Side {
                who: w,
                fate: Fate::UsedFromPool,
                card: x,
            });
        }
        self.note(LogEntry::Card {
            who: w,
            deed: Deed::Amalgamate,
            card: c,
        });
        self.summon(w, c, How::Special, Spot::Outside);
    }

    /// Graveyard places (last first) of the monsters that make `amalgam` from the graveyard: its main deck monsters
    /// matching the materials' filter, the most recent ones.
    fn graveyard_materials(&self, w: Who, amalgam: CardId) -> Option<Vec<usize>> {
        let m = self.card(amalgam).materials.as_ref()?;
        let found: Vec<usize> = (0..self.side(w).graveyard.len())
            .rev()
            .filter(|&i| {
                let d = self.card(self.side(w).graveyard[i]);
                d.kind.is_monster() && !d.kind.is_vestige() && m.filter.matches(d)
            })
            .take(usize::from(m.count))
            .collect();
        (found.len() == usize::from(m.count)).then_some(found)
    }

    /// `AmalgamFromGraveyard`: a random Amalgam of the pool's vestiges whose materials wait in the graveyard is
    /// summoned, if there is room; the materials are banished.
    pub(in crate::game) fn graveyard_amalgam(&mut self, w: Who) {
        if !self.piloted(w) || self.side(w).free_monster_zone().is_none() {
            return;
        }
        let mut amalgams = self.vestiges(w, Kind::Amalgam);
        amalgams.retain(|&c| self.graveyard_materials(w, c).is_some());
        let Some(c) = self.rng.pick(&amalgams) else {
            return;
        };
        let Some(places) = self.graveyard_materials(w, c) else {
            return;
        };
        // `places` runs from the last card down: each removal leaves the places before it where they were.
        let gone: Vec<CardId> = places
            .into_iter()
            .map(|i| self.banish_graveyard_card(w, i, true))
            .collect();
        self.graveyard_banished(w, &gone);
        self.note(LogEntry::Card {
            who: w,
            deed: Deed::Amalgamate,
            card: c,
        });
        self.summon(w, c, How::Special, Spot::Outside);
    }

    fn send_materials(&mut self, w: Who, zones: &[usize]) {
        for &z in zones {
            if let Some(m) = self.leave_field(w, z, Exit::To(Pile::Graveyard)) {
                self.note(LogEntry::Side {
                    who: w,
                    fate: Fate::UsedAsMaterial,
                    card: m.card,
                });
            }
        }
    }
}
