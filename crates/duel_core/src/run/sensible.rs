//! The "sensible" choices outside the fights (path, rewards, rest sites, shop, powers, picks by card value): Mirror Bot's,
//! and the `sensible` policy of `devtools runs`.

use crate::card::CardId;
use crate::content::Content;
use crate::run::{NodeKind, NodeRef, Run, ShopStock};

/// The bot rests below this part of the starting life, and swaps a card above it (if one is worth it).
const REST_BELOW: f64 = 0.5;

/// One thing bought at the Reminder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purchase {
    /// The card on this shelf.
    Card(usize),
    Relic,
    /// Paying to remove this card.
    Removal(CardId),
}

/// Picks by `scores` (one per `CardId`: the card's value for the run's Doctrine, which the caller measures).
pub struct Chooser<'a> {
    pub scores: &'a [f32],
}

impl Chooser<'_> {
    fn score(&self, id: CardId) -> f32 {
        self.scores.get(id).copied().unwrap_or(0.0)
    }

    /// The index of the best of `cards` by score (the first one on a tie).
    pub fn best(&self, cards: &[CardId]) -> usize {
        let mut best = 0;
        for (i, &id) in cards.iter().enumerate() {
            if self.score(id) > self.score(cards[best]) {
                best = i;
            }
        }
        best
    }

    /// The index of the worst of `cards` by score.
    pub fn worst(&self, cards: &[CardId]) -> usize {
        let mut worst = 0;
        for (i, &id) in cards.iter().enumerate() {
            if self.score(id) < self.score(cards[worst]) {
                worst = i;
            }
        }
        worst
    }

    /// `true` when the run's life is under [`REST_BELOW`].
    fn low(c: &Content, run: &Run) -> bool {
        f64::from(run.start_life) < REST_BELOW * f64::from(c.rules.player_life_points)
    }

    /// How wanted a node is (lowest first): a rest site when low, else a fight or chest before an event (more rewards).
    pub fn rank(c: &Content, run: &Run, node: NodeRef) -> usize {
        match run.map.node(node).map(|n| n.kind) {
            Some(NodeKind::Rest) if Self::low(c, run) => 0,
            Some(NodeKind::Fight | NodeKind::Boss | NodeKind::Chest) => 1,
            _ => 2,
        }
    }

    /// The first of the most wanted nodes.
    pub fn node(&self, c: &Content, run: &Run, choices: &[NodeRef]) -> NodeRef {
        *choices
            .iter()
            .min_by_key(|&&n| Self::rank(c, run, n))
            .expect("a choice")
    }

    /// Slots of the offer to take: the best ones, `picks` of them.
    pub fn reward(&self, c: &Content, offer: &[CardId]) -> Vec<usize> {
        let max = c.rules.reward.picks.min(offer.len());
        let mut slots: Vec<usize> = (0..offer.len()).collect();
        slots.sort_by(|&a, &b| self.score(offer[b]).total_cmp(&self.score(offer[a])));
        slots.truncate(max);
        slots.sort_unstable();
        slots
    }

    /// The worst card of the deck that some card it can be swapped for beats, if any.
    pub fn swap_wanted(&self, c: &Content, run: &Run) -> Option<CardId> {
        let cards = run.swappable(c);
        let worst = *cards.get(self.worst(&cards))?;
        let better = run
            .swap_options(c, worst)
            .iter()
            .any(|&o| self.score(o) > self.score(worst));
        better.then_some(worst)
    }

    /// The slot of the offer to take for `out`: the best card, if it beats `out`.
    pub fn swap_slot(&self, out: CardId, offer: &[CardId]) -> Option<usize> {
        let best = self.best(offer);
        let card = *offer.get(best)?;
        (self.score(card) > self.score(out)).then_some(best)
    }

    /// `true` = rest (life), `false` = prepare (swap a card).
    pub fn rest(&self, c: &Content, run: &Run, can_swap: bool) -> bool {
        !can_swap || Self::low(c, run)
    }

    /// The next thing to buy, `None` to leave. In order: a curse removed, the relic, the best card above the deck's
    /// average, the worst card removed if it is below that average.
    pub fn purchase(&self, c: &Content, run: &Run, stock: &ShopStock) -> Option<Purchase> {
        let deck = run.deck(c);
        let average = deck.iter().map(|&id| self.score(id)).sum::<f32>() / deck.len().max(1) as f32;
        let can_remove = run.shards >= run.removal_price(c);
        let removable = run.removable(c);
        if can_remove && let Some(&curse) = removable.iter().find(|&&id| c.cards.get(id).curse) {
            return Some(Purchase::Removal(curse));
        }
        if stock.relic.as_ref().is_some_and(|(_, p)| run.shards >= *p) {
            return Some(Purchase::Relic);
        }
        let best = stock
            .cards
            .iter()
            .enumerate()
            .filter(|(_, s)| run.shelf_refusal(c, s).is_none() && self.score(s.card) > average)
            .max_by(|a, b| self.score(a.1.card).total_cmp(&self.score(b.1.card)));
        if let Some((shelf, _)) = best {
            return Some(Purchase::Card(shelf));
        }
        let worst = *removable.get(self.worst(&removable))?;
        (can_remove && self.score(worst) < average).then_some(Purchase::Removal(worst))
    }

    /// The powers to bring to the next fights: the last ones earned, up to the loadout.
    pub fn equip(&self, owned: &[String], loadout: usize) -> Vec<String> {
        let max = loadout.min(owned.len()).max(1);
        owned[owned.len().saturating_sub(max)..].to_vec()
    }
}
