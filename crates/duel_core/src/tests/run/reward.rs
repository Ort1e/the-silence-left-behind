//! The card reward offers (`run/reward.rs`).

use super::*;
use crate::card::Rarity;
use crate::run::reward::*;

#[test]
fn offers_follow_the_rules() {
    let c = test_content();
    let r = &c.rules.reward;
    for seed in 1..500 {
        let mut rng = Rng::new(seed);
        let offer = reward_offer(c, "dirgewrought", 0, &mut rng).unwrap();
        assert_eq!(offer.len(), r.offered, "seed {seed}");
        for &id in &offer {
            let d = c.cards.get(id);
            assert!(!d.draft, "{} is a draft card", d.id);
            assert_eq!(c.card_source[&id], "archetypes/dirgewrought");
            let n = offer.iter().filter(|&&o| o == id).count();
            assert!(n <= r.max_copies, "seed {seed}: {} x{n}", d.id);
        }
    }
}

#[test]
fn full_vestiges_leave_out_vestige_cards() {
    let c = test_content();
    let full = c.rules.deck.vestiges_max;
    for seed in 1..300 {
        let offer = reward_offer(c, "dirgewrought", full, &mut Rng::new(seed)).unwrap();
        assert!(
            offer.iter().all(|&id| !c.cards.get(id).kind.is_vestige()),
            "seed {seed}"
        );
    }
    // One slot left: at most one Vestige in the offer.
    for seed in 1..300 {
        let offer = reward_offer(c, "dirgewrought", full - 1, &mut Rng::new(seed)).unwrap();
        let n = offer
            .iter()
            .filter(|&&id| c.cards.get(id).kind.is_vestige())
            .count();
        assert!(n <= 1, "seed {seed}: {n} Vestiges for 1 slot");
    }
    let pool = reward_pool(c, "dirgewrought", 0);
    assert!(pool.iter().any(|&id| c.cards.get(id).kind.is_vestige()));
}

#[test]
fn unique_cards_are_never_offered() {
    let c = test_content();
    let spire = c.cards.find("unfinished_spire").unwrap();
    assert_eq!(c.cards.get(spire).rarity, Rarity::Unique);
    assert!(!reward_pool(c, "dirgewrought", 0).contains(&spire));
    for seed in 1..500 {
        let offer = reward_offer(c, "dirgewrought", 0, &mut Rng::new(seed)).unwrap();
        assert!(!offer.contains(&spire), "seed {seed}");
    }
}

#[test]
fn same_seed_same_offer() {
    let c = test_content();
    for seed in 1..50 {
        let a = reward_offer(c, "dirgewrought", 1, &mut Rng::new(seed)).unwrap();
        let b = reward_offer(c, "dirgewrought", 1, &mut Rng::new(seed)).unwrap();
        assert_eq!(a, b);
    }
}

#[test]
fn rarity_split_follows_the_weights() {
    let c = test_content();
    let w = &c.rules.reward.rarity_weights;
    let total = f64::from(w.common + w.uncommon + w.rare);
    let mut counts = [0usize; 3];
    let mut n = 0usize;
    let mut rng = Rng::new(7);
    for _ in 0..4000 {
        for id in reward_offer(c, "dirgewrought", 0, &mut rng).unwrap() {
            let r = c.cards.get(id).rarity;
            counts[RARITIES.iter().position(|&x| x == r).unwrap()] += 1;
            n += 1;
        }
    }
    // The max-copies cap pushes a few slots to another rarity: allow 5 points of drift.
    for (i, wt) in [w.common, w.uncommon, w.rare].into_iter().enumerate() {
        let got = counts[i] as f64 / n as f64;
        let want = f64::from(wt) / total;
        assert!(
            (got - want).abs() < 0.05,
            "{:?}: {got:.3} vs {want:.3}",
            RARITIES[i]
        );
    }
}

#[test]
fn take_rewards_checks_the_slots() {
    let c = test_content();
    let r = &c.rules.reward;
    let offer = vec![3, 3, 5, 8, 9];
    assert_eq!(take_rewards(&offer, &[0, 1], r).unwrap(), vec![3, 3]);
    assert_eq!(take_rewards(&offer, &[4, 2], r).unwrap(), vec![9, 5]);
    assert!(take_rewards(&offer, &[1, 1], r).is_err());
    assert_eq!(take_rewards(&offer, &[1], r).unwrap(), vec![3]);
    assert!(take_rewards(&offer, &[], r).unwrap().is_empty());
    assert!(take_rewards(&offer, &[0, 1, 2], r).is_err());
    assert!(take_rewards(&offer, &[0, 5], r).is_err());
}

#[test]
fn unknown_archetype_is_an_error() {
    let c = test_content();
    assert!(reward_offer(c, "nope", 0, &mut Rng::new(1)).is_err());
}
