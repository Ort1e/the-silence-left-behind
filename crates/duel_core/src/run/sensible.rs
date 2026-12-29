//! The "sensible" choices outside the fights (path, rewards, rest sites, shop, powers, picks by card value): Mirror Bot's,
//! and the `sensible` policy of `devtools runs`.

use crate::card::{CardDef, CardId, Cost};
use crate::content::Slot;
use crate::content::{Content, EventChoice, EventDef, EventOutcome};
use crate::run::{NodeKind, NodeRef, Risk, Run, ShopStock, Stat};

/// The bot rests below this part of the starting life, and swaps a card above it (if one is worth it).
const REST_BELOW: f64 = 0.5;
/// The share of its maximum life from which a run takes on an elite.
const ELITE_FROM: f64 = 0.7;
/// A card is only given up (removed or swapped) when its value is below minus this. Each value is measured to about ±0.02,
/// and it says what one more copy does, not what one fewer does: giving up a card the deck needs (a material) costs far
/// more than keeping a weak one. Three errors, so only cards that are clearly bad go.
const CLEARLY_BAD: f32 = 0.06;

/// The life a card's effects ask as their costs.
fn life_cost(card: &CardDef) -> i32 {
    let costs = card.effects.iter().filter_map(|e| match e.cost {
        Some(Cost::Life(n)) => Some(n),
        _ => None,
    });
    costs.sum()
}

/// A deck built to pay life as it fights (curses don't count: nobody builds on them).
fn pays_life(c: &Content, run: &Run) -> bool {
    let deck = run.deck(c);
    let mut cards = deck.iter().map(|&id| c.cards.get(id));
    cards.any(|card| !card.curse && life_cost(card) > 0)
}

/// One thing bought at the Reminder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purchase {
    /// The card on this shelf.
    Card(usize),
    Relic,
    Gear,
    /// Paying to remove this card.
    Removal(CardId),
}

/// One change of what is worn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GearChange {
    Wear(String),
    TakeOff(String),
}

/// What the run's stats are worth with these pieces worn: a step reached counts most, then Vigor's life, Memory's
/// shards, and Focus, which is nothing between its steps.
fn loadout_worth(c: &Content, run: &mut Run, worn: &[String]) -> i32 {
    let old = std::mem::replace(&mut run.gear.worn, worn.to_vec());
    let worth = Stat::ALL.into_iter().map(|stat| {
        let weight = match stat {
            Stat::Vigor => 10,
            Stat::Focus => 1,
            Stat::Memory => 4,
        };
        30 * run.steps_reached(c, stat) as i32 + weight * run.stat(c, stat)
    });
    // A piece or a set that acts in a fight is worth about a step.
    let acting = c.gear_perks(&run.gear.worn).len() as i32;
    let worth = worth.sum::<i32>() + 20 * acting;
    run.gear.worn = old;
    worth
}

/// The pieces to wear among those owned and `extra`, and what they are worth. What is worn now stays on a tie.
fn best_loadout(c: &Content, run: &Run, extra: Option<&str>) -> (Vec<String>, i32) {
    let owned = run
        .gear
        .worn
        .iter()
        .chain(&run.gear.bag)
        .map(String::as_str);
    let owned: Vec<&str> = owned.chain(extra).collect();
    let mut sets: Vec<Vec<String>> = vec![Vec::new()];
    for slot in Slot::ALL {
        let fits = |id: &&&str| c.piece(id).is_some_and(|g| g.slot == slot);
        let mut next = sets.clone();
        for id in owned.iter().filter(fits) {
            next.extend(
                sets.iter()
                    .map(|s| [s.clone(), vec![(*id).to_owned()]].concat()),
            );
        }
        sets = next;
    }
    let mut run = run.clone();
    let worn = run.gear.worn.clone();
    let mut best = (worn.clone(), loadout_worth(c, &mut run, &worn));
    for set in sets {
        let worth = loadout_worth(c, &mut run, &set);
        if worth > best.1 {
            best = (set, worth);
        }
    }
    best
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
        f64::from(run.start_life) < REST_BELOW * f64::from(run.max_life(c))
    }

    /// `true` when the run's life is high enough for an elite ([`ELITE_FROM`]).
    fn healthy(c: &Content, run: &Run) -> bool {
        f64::from(run.start_life) >= ELITE_FROM * f64::from(run.max_life(c))
    }

    /// How wanted a node is (lowest first): a rest site when low, an elite when healthy, else a fight or chest before an event (more rewards).
    pub fn rank(c: &Content, run: &Run, node: NodeRef) -> usize {
        match run.map.node(node).map(|n| n.kind) {
            Some(NodeKind::Rest) if Self::low(c, run) => 0,
            // An elite when healthy, for its piece; else anything before it.
            Some(NodeKind::Elite) if Self::healthy(c, run) => 1,
            Some(NodeKind::Fight | NodeKind::Boss | NodeKind::Chest) => 2,
            Some(NodeKind::Elite) => 4,
            _ => 3,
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
    pub fn reward(&self, c: &Content, run: &Run, offer: &[CardId]) -> Vec<usize> {
        let max = run.reward_picks(c).min(offer.len());
        let mut slots: Vec<usize> = (0..offer.len()).collect();
        slots.sort_by(|&a, &b| self.score(offer[b]).total_cmp(&self.score(offer[a])));
        slots.truncate(max);
        slots.sort_unstable();
        slots
    }

    /// `true` when `card` is bad enough to be given up.
    fn clearly_bad(&self, card: CardId) -> bool {
        self.score(card) < -CLEARLY_BAD
    }

    /// The worst card of the deck, if it is clearly bad and some card it can be swapped for beats it.
    pub fn swap_wanted(&self, c: &Content, run: &Run) -> Option<CardId> {
        let cards = run.swappable(c);
        let worst = *cards.get(self.worst(&cards))?;
        let better = run
            .swap_options(c, worst)
            .iter()
            .any(|&o| self.score(o) > self.score(worst));
        (better && self.clearly_bad(worst)).then_some(worst)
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

    /// The card of `cards` worth getting rid of, if any: a curse, else the worst one when it is clearly bad.
    pub fn removal(&self, c: &Content, cards: &[CardId]) -> Option<CardId> {
        if let Some(&curse) = cards.iter().find(|&&id| c.cards.get(id).curse) {
            return Some(curse);
        }
        let worst = *cards.get(self.worst(cards))?;
        self.clearly_bad(worst).then_some(worst)
    }

    /// The best of the `safe` choices (the first one on a tie): what each gives, weighed in life points.
    pub fn event_choice(&self, c: &Content, run: &Run, safe: &[usize]) -> Option<usize> {
        let choices = run.event_choices(c);
        let def = run.event(c)?;
        let mut best: Option<(usize, f64)> = None;
        for &i in safe {
            let worth = self.choice_worth(c, run, def, &choices[i]);
            if best.is_none_or(|(_, w)| worth > w) {
                best = Some((i, worth));
            }
        }
        best.map(|(i, _)| i)
    }

    fn choice_worth(&self, c: &Content, run: &Run, def: &EventDef, choice: &EventChoice) -> f64 {
        let side = |outcomes: &[EventOutcome], then: Option<&str>| {
            let gives = outcomes.iter().map(|o| self.outcome_worth(c, run, o));
            gives.sum::<f64>() + then.map_or(0.0, |page| self.page_worth(c, run, def, page))
        };
        let rolled = choice.odds.as_ref().map_or(0.0, |odds| {
            let good = f64::from(odds.percent) / 100.0;
            good * side(&odds.good.outcomes, odds.good.then.as_deref())
                + (1.0 - good) * side(&odds.bad.outcomes, odds.bad.then.as_deref())
        });
        side(&choice.outcomes, choice.then.as_deref()) + rolled
    }

    /// Its best choice, as far as the run can pay and survive it now (`check` refuses pages that loop).
    fn page_worth(&self, c: &Content, run: &Run, def: &EventDef, page: &str) -> f64 {
        let open = def
            .choices_on(Some(page))
            .iter()
            .filter(|x| run.shards_missing(x).is_none() && run.choice_risk(c, x) == Risk::None);
        let worths = open.map(|x| self.choice_worth(c, run, def, x));
        worths.reduce(f64::max).unwrap_or(0.0)
    }

    /// What an outcome is worth, in life points of the run. First guesses, judged by whole runs (docs/plans/events.md).
    fn outcome_worth(&self, c: &Content, run: &Run, o: &EventOutcome) -> f64 {
        const SHARD: f64 = 10.0;
        const CURSE: f64 = -700.0;
        const UNWANTED: f64 = -500.0;
        match o {
            // No more than the life missing. A loss weighs double when low, and double again for a deck
            // that needs its life to play its cards.
            EventOutcome::Life(n) if *n >= 0 => {
                f64::from((*n).min(run.max_life(c) - run.start_life))
            }
            EventOutcome::Life(n) => {
                let low = if Self::low(c, run) { 2.0 } else { 1.0 };
                let needed = if pays_life(c, run) { 2.0 } else { 1.0 };
                low * needed * f64::from(*n)
            }
            EventOutcome::RemoveCard => match self.removal(c, &run.removable(c)) {
                Some(id) if c.cards.get(id).curse => -CURSE,
                Some(_) => 500.0,
                None => UNWANTED,
            },
            EventOutcome::SwapCard if self.swap_wanted(c, run).is_some() => 500.0,
            EventOutcome::SwapCard => UNWANTED,
            EventOutcome::CopyCard => {
                let cards = run.copyable(c);
                let good = cards.iter().any(|&id| self.score(id) > 0.0);
                if good { 500.0 } else { 0.0 }
            }
            EventOutcome::GenericRelic => {
                let all = c.relics.iter().filter(|r| r.implemented() && !r.event_only);
                let left = all.into_iter().any(|r| !run.relics.contains(&r.id));
                if left { 1000.0 } else { 0.0 }
            }
            EventOutcome::Relic(id) if !run.relics.contains(id) => 1200.0,
            EventOutcome::Relic(_) => 0.0,
            EventOutcome::UnlockPower | EventOutcome::PickRare(_) => 900.0,
            EventOutcome::PickStaple(_) | EventOutcome::Card(_) => 400.0,
            // A curse that asks life to go away is that much worse.
            EventOutcome::GainCurse(id) => {
                let card = c.cards.find(id).map(|id| c.cards.get(id));
                CURSE - f64::from(card.map_or(0, life_cost))
            }
            EventOutcome::Shards(min, max) => SHARD * f64::from(min + max) / 2.0,
            EventOutcome::PayShards(n) => -SHARD * f64::from(*n),
            EventOutcome::NextFight(percent) => -20.0 * f64::from(*percent),
            EventOutcome::Nothing => 0.0,
        }
    }

    /// The next thing to buy, `None` to leave. In order: a curse removed, the relic, the best card above the deck's
    /// average, the worst card removed if it is clearly bad.
    pub fn purchase(&self, c: &Content, run: &Run, stock: &ShopStock) -> Option<Purchase> {
        let deck = run.deck(c);
        let average = deck.iter().map(|&id| self.score(id)).sum::<f32>() / deck.len().max(1) as f32;
        let can_remove = run.shards >= run.removal_price(c);
        let removable = run.removable(c);
        let removal = self.removal(c, &removable).filter(|_| can_remove);
        if let Some(curse) = removal.filter(|&id| c.cards.get(id).curse) {
            return Some(Purchase::Removal(curse));
        }
        if stock.relic.as_ref().is_some_and(|(_, p)| run.shards >= *p) {
            return Some(Purchase::Relic);
        }
        if self.gear_wanted(c, run, stock) {
            return Some(Purchase::Gear);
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
        removal.map(Purchase::Removal)
    }

    /// Where the next point goes: Vigor to its first step, Focus to its second, Vigor to its second, then Memory.
    pub fn raise(&self, c: &Content, run: &Run) -> Option<Stat> {
        let (first, second) = c.rules.stats.steps;
        let order = [
            (Stat::Vigor, first),
            (Stat::Focus, second),
            (Stat::Vigor, second),
            (Stat::Memory, u32::MAX),
        ];
        (run.stats.points > 0).then(|| {
            order
                .into_iter()
                .find(|&(stat, up_to)| run.stats.of(stat) < up_to)
                .map_or(Stat::Memory, |(stat, _)| stat)
        })
    }

    /// `true` if the piece on the shelf can be paid and makes a better loadout.
    fn gear_wanted(&self, c: &Content, run: &Run, stock: &ShopStock) -> bool {
        stock.gear.as_ref().is_some_and(|(id, price)| {
            run.shards >= *price && best_loadout(c, run, Some(id)).1 > best_loadout(c, run, None).1
        })
    }

    /// The slot of the boss's offer to take: the piece of the best loadout (the first one on a tie).
    pub fn gear(&self, c: &Content, run: &Run, offer: &[String]) -> Option<usize> {
        let worth = |i: &usize| best_loadout(c, run, Some(&offer[*i])).1;
        (0..offer.len()).rev().max_by_key(worth)
    }

    /// The next change towards the best loadout, `None` once it is worn. A change the life doesn't allow is left.
    pub fn dress(&self, c: &Content, run: &Run) -> Option<GearChange> {
        let (want, _) = best_loadout(c, run, None);
        let allowed = |change: &GearChange| {
            let mut after = run.clone();
            match change {
                GearChange::Wear(id) => after.wear(c, id).is_ok(),
                GearChange::TakeOff(id) => after.take_off(c, id).is_ok(),
            }
        };
        let wear = want.iter().filter(|id| !run.gear.worn.contains(id));
        let slot = |id: &str| c.piece(id).map(|g| g.slot);
        let off = run
            .gear
            .worn
            .iter()
            .filter(|id| !want.iter().any(|w| slot(w) == slot(id)));
        let mut changes = wear
            .map(|id| GearChange::Wear(id.clone()))
            .chain(off.map(|id| GearChange::TakeOff(id.clone())));
        changes.find(allowed)
    }

    /// The next branch to choose: for the first owned power playing its root, the open branch of the stat with the
    /// most points (the first in `data/` on a tie).
    pub fn branch(&self, c: &Content, run: &Run) -> Option<(String, Stat)> {
        let powers = &c.archetype(&run.archetype)?.powers;
        let rootless = run
            .powers
            .iter()
            .filter(|id| run.active_branch(c, id).is_none());
        rootless.into_iter().find_map(|id| {
            let branches = &powers.iter().find(|p| &p.id == id)?.branches;
            let open = branches
                .iter()
                .map(|b| b.stat)
                .filter(|&s| run.steps_reached(c, s) > 0);
            let best = open.rev().max_by_key(|&s| run.stat(c, s))?;
            Some((id.clone(), best))
        })
    }

    /// The powers to bring to the next fights: the last ones earned, up to the loadout.
    pub fn equip(&self, owned: &[String], loadout: usize) -> Vec<String> {
        let max = loadout.min(owned.len()).max(1);
        owned[owned.len().saturating_sub(max)..].to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_clearly_bad_card_is_given_up() {
        let chooser = Chooser {
            scores: &[-0.05, -0.08, 0.1],
        };
        assert!(!chooser.clearly_bad(0));
        assert!(chooser.clearly_bad(1));
    }

    #[test]
    fn life_counts_for_more_when_the_cards_ask_for_it() {
        let c = crate::test_support::test_content();
        let chooser = Chooser { scores: &[] };
        let worth = |doctrine: &str, o: EventOutcome| {
            let run = Run::new(c, doctrine, 1).expect("a run");
            chooser.outcome_worth(c, &run, &o)
        };
        let loss = || EventOutcome::Life(-500);
        assert_eq!(worth("dirgewrought", loss()), -500.0);
        assert_eq!(worth("lychgate", loss()), -1000.0);
        let curse = |id: &str| EventOutcome::GainCurse(id.to_string());
        let free = worth("dirgewrought", curse("rotting_burden"));
        assert_eq!(worth("dirgewrought", curse("thorned_debt")), free - 500.0);
    }
}
