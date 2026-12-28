//! What holds for the chain in every fight, which no single board can say.

use super::*;
use crate::bot;
use crate::tests::bots::enemies;

/// Whatever is played, a chain ends: it is open only while you are asked something, and the fight goes on to its end.
#[test]
fn a_chain_is_open_only_while_you_are_asked() {
    let c = test_content();
    for enemy in enemies(c) {
        for (seed, class) in [(1, "dirgewrought"), (2, "lychgate"), (3, "dirgewrought")] {
            let mut g = fight(c, class, &enemy, seed, None).unwrap();
            let mut rng = crate::rng::Rng::new(seed);
            for _ in 0..bot::MAX_STEPS {
                let actions = g.legal_actions();
                if actions.is_empty() {
                    break;
                }
                let a = actions[rng.below(actions.len())].clone();
                g.apply(a.clone()).unwrap();
                let asked =
                    g.queue.window.is_some() || g.queue.prompt.is_some() || g.choosing_power;
                assert!(
                    g.links().is_none() || asked || g.outcome.is_some(),
                    "{enemy} seed {seed}: a chain left open after {a:?}"
                );
            }
            assert!(g.outcome.is_some(), "{enemy} seed {seed}: not over");
        }
    }
}
