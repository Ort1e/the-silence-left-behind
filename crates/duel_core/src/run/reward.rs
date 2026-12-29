//! The card reward after a fight (docs/design/game-design.md, "Rewards & powers"):
//! `offered` cards from the archetype, at most `max_copies` of one card, the player takes `picks`.
//! Numbers in `data/rules.ron` (`reward`).

use crate::card::{CardId, Rarity};
use crate::content::{Content, RewardRules};
use crate::rng::Rng;

/// Rarities from lowest to highest.
pub(crate) const RARITIES: [Rarity; 3] = [Rarity::Common, Rarity::Uncommon, Rarity::Rare];

/// The cards a reward can offer: the archetype's non-draft cards. Vestiges are left
/// out once the Vestiges are full (`vestiges_len` cards already in it).
pub fn reward_pool(c: &Content, archetype: &str, vestiges_len: usize) -> Vec<CardId> {
    let extra_full = vestiges_len >= c.rules.deck.vestiges_max;
    let mut pool = c.cards_from(&format!("archetypes/{archetype}"));
    pool.retain(|&id| {
        let d = c.cards.get(id);
        !d.draft && d.rarity != Rarity::Unique && !(extra_full && d.kind.is_vestige())
    });
    pool
}

/// Cards in the Vestiges: the archetype's starter plus the Vestiges among `cards` (ids).
pub fn vestiges_len(c: &Content, archetype: &str, cards: &[String]) -> usize {
    let starter = c.archetype(archetype).map_or(0, |a| {
        a.starter.extra.iter().map(|(_, n)| *n as usize).sum()
    });
    let rewards = cards
        .iter()
        .filter_map(|id| c.cards.find(id))
        .filter(|&id| c.cards.get(id).kind.is_vestige())
        .count();
    starter + rewards
}

/// A card reward offer. Each slot rolls a rarity from `rarity_weights`, then a card of that
/// rarity with fewer than `max_copies` in the offer; if there is none, the nearest rarity
/// (lower first). The offer holds at most as many Vestiges as the Vestiges have room
/// for, so any pick fits. It is shorter than `offered` only if the pool runs out.
pub fn reward_offer(
    c: &Content,
    archetype: &str,
    vestiges_len: usize,
    rng: &mut Rng,
) -> Result<Vec<CardId>, String> {
    reward_offer_of(c, archetype, vestiges_len, c.rules.reward.offered, rng)
}

/// `reward_offer` with `offered` cards.
pub(crate) fn reward_offer_of(
    c: &Content,
    archetype: &str,
    vestiges_len: usize,
    offered: usize,
    rng: &mut Rng,
) -> Result<Vec<CardId>, String> {
    if c.archetype(archetype).is_none() {
        return Err(format!("unknown archetype '{archetype}'"));
    }
    let rules = &c.rules.reward;
    let pool = reward_pool(c, archetype, vestiges_len);
    let w = &rules.rarity_weights;
    let weights = [w.common, w.uncommon, w.rare];
    let total: u32 = weights.iter().sum();
    if total == 0 {
        return Err("rules.ron: reward rarity weights sum to 0".to_owned());
    }
    let room = c.rules.deck.vestiges_max.saturating_sub(vestiges_len);
    let mut offer: Vec<CardId> = Vec::with_capacity(offered);
    for _ in 0..offered {
        let extra_room = offer
            .iter()
            .filter(|&&o| c.cards.get(o).kind.is_vestige())
            .count()
            < room;
        let mut roll = rng.below(total as usize) as u32;
        let mut rolled = 0;
        for (i, &wt) in weights.iter().enumerate() {
            if roll < wt {
                rolled = i;
                break;
            }
            roll -= wt;
        }
        // Rolled rarity, then lower ones (nearest first), then higher ones.
        let order = (0..=rolled).rev().chain(rolled + 1..RARITIES.len());
        let mut picked = None;
        for r in order {
            let choices: Vec<CardId> = pool
                .iter()
                .copied()
                .filter(|&id| c.cards.get(id).rarity == RARITIES[r])
                .filter(|id| offer.iter().filter(|o| *o == id).count() < rules.max_copies)
                .filter(|&id| extra_room || !c.cards.get(id).kind.is_vestige())
                .collect();
            if let Some(id) = rng.pick(&choices) {
                picked = Some(id);
                break;
            }
        }
        match picked {
            Some(id) => offer.push(id),
            None => break,
        }
    }
    Ok(offer)
}

/// The cards the player takes: at most `picks` different slots of the offer, none is fine. A card
/// offered twice can be taken twice (two slots).
pub fn take_rewards(
    offer: &[CardId],
    slots: &[usize],
    rules: &RewardRules,
) -> Result<Vec<CardId>, String> {
    if slots.len() > rules.picks {
        return Err(format!(
            "take {} cards at most, not {}",
            rules.picks,
            slots.len()
        ));
    }
    let mut out = Vec::with_capacity(slots.len());
    for (i, &s) in slots.iter().enumerate() {
        if s >= offer.len() {
            return Err(format!("no card in slot {s} (offer has {})", offer.len()));
        }
        if slots[..i].contains(&s) {
            return Err(format!("slot {s} picked twice"));
        }
        out.push(offer[s]);
    }
    Ok(out)
}

impl super::Run {
    /// A card reward offer, drawn now.
    pub(super) fn reward_state(&mut self, c: &Content) -> Result<super::RunState, String> {
        let extra = self.vestiges_len(c);
        let offered = self.reward_offered(c);
        let offer = reward_offer_of(c, &self.archetype, extra, offered, &mut self.rng)?;
        Ok(super::RunState::Reward(offer))
    }
}
