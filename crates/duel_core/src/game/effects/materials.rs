//! Cortege, Effigy and Accord materials (the enemy's Amalgams: `game/enemy/vestiges.rs`).

use crate::card::{Action, CardId, Kind, Materials, Trigger};
use crate::game::{Game, Who};

impl Game {
    /// Cortege materials: all match the filter, `with_one` is met, and the Cortege rating is reached
    /// (a Cortege material counts as 1 or as its rating). At least 2 materials for a Cortege-2 or more.
    pub(in crate::game) fn cortege_materials_ok(&self, cards: &[CardId], m: &Materials) -> bool {
        let k = cards.len();
        if k == 0 || (m.count >= 2 && k < 2) {
            return false;
        }
        if !cards.iter().all(|&c| m.filter.matches(self.card(c))) {
            return false;
        }
        if let Some(one) = &m.with_one
            && !cards.iter().any(|&c| one.matches(self.card(c)))
        {
            return false;
        }
        let max: usize = cards
            .iter()
            .map(|&c| {
                let d = self.card(c);
                if d.kind == Kind::Cortege {
                    usize::from(d.cortege_rating.max(1))
                } else {
                    1
                }
            })
            .sum();
        k <= usize::from(m.count) && usize::from(m.count) <= max
    }

    /// Effigy materials: exactly `count` matching cards (same level if asked), or the alternate set.
    pub(in crate::game) fn effigy_materials_ok(&self, cards: &[CardId], m: &Materials) -> bool {
        let level = cards.first().map_or(0, |&c| self.card(c).level);
        let ok = cards.len() == usize::from(m.count)
            && cards.iter().all(|&c| {
                let d = self.card(c);
                m.filter.matches(d) && !d.no_effigy_material
            })
            && m.with_one
                .as_ref()
                .is_none_or(|one| cards.iter().any(|&c| one.matches(self.card(c))))
            && (!m.same_level || (level > 0 && cards.iter().all(|&c| self.card(c).level == level)));
        ok || m
            .or
            .as_ref()
            .is_some_and(|o| self.effigy_materials_ok(cards, o))
    }

    /// The materials a Finale-style Cortege summon of `cortege` would use, if there is a legal set: each with
    /// whether it is already banished, and its index in that pile. Banished ones first (`CortegeSummonBanished`),
    /// then the graveyard's cards without a graveyard effect.
    pub(in crate::game) fn graveyard_cortege_materials(
        &self,
        cortege: CardId,
        summon: &Action,
    ) -> Option<Vec<(bool, usize)>> {
        let mut m = self.card(cortege).materials.clone()?;
        if matches!(summon, Action::CortegeSummonFewer) {
            m.count = m.count.saturating_sub(1).max(1);
        }
        let player = &self.board.player;
        let card = |&(banished, i): &(bool, usize)| match banished {
            true => player.banished[i],
            false => player.graveyard[i],
        };
        let mut pool: Vec<(bool, usize)> =
            (0..player.graveyard.len()).map(|i| (false, i)).collect();
        pool.sort_by_key(|x| {
            let effects = &self.card(card(x)).effects;
            effects
                .iter()
                .any(|e| e.trigger == Trigger::BanishFromGraveyard)
        });
        if matches!(summon, Action::CortegeSummonBanished) {
            let banished = (0..player.banished.len()).map(|i| (true, i));
            pool.splice(0..0, banished);
        }
        pool.retain(|x| self.card(card(x)).kind.is_monster());
        let places: Vec<usize> = (0..pool.len()).collect();
        for k in 1..=usize::from(m.count) {
            for combo in combinations(&places, k) {
                let set: Vec<(bool, usize)> = combo.iter().map(|&i| pool[i]).collect();
                let cards: Vec<CardId> = set.iter().map(card).collect();
                if self.cortege_materials_ok(&cards, &m) {
                    return Some(set);
                }
            }
        }
        None
    }

    /// The cards of `w`'s monsters in `zones`.
    pub(crate) fn zone_cards(&self, w: Who, zones: &[usize]) -> Vec<CardId> {
        zones
            .iter()
            .filter_map(|&z| self.side(w).monsters[z].as_ref().map(|m| m.card))
            .collect()
    }

    /// Accord materials: all match the filter, exactly one is a herald, and the levels add up to
    /// the Accord monster's level.
    pub(in crate::game) fn accord_materials_ok(&self, cards: &[CardId], accord: CardId) -> bool {
        let d = self.card(accord);
        let Some(m) = &d.materials else {
            return false;
        };
        let levels: u32 = cards.iter().map(|&c| u32::from(self.card(c).level)).sum();
        cards.len() >= usize::from(m.count).max(2)
            && cards.iter().all(|&c| m.filter.matches(self.card(c)))
            && cards.iter().filter(|&&c| self.card(c).herald).count() == 1
            && levels == u32::from(d.level)
    }
}

/// All k-element combinations of `items`, in order.
pub(in crate::game) fn combinations(items: &[usize], k: usize) -> Vec<Vec<usize>> {
    if k == 0 {
        return vec![vec![]];
    }
    if items.len() < k {
        return vec![];
    }
    let mut out = Vec::new();
    for i in 0..=items.len() - k {
        for mut rest in combinations(&items[i + 1..], k - 1) {
            rest.insert(0, items[i]);
            out.push(rest);
        }
    }
    out
}
