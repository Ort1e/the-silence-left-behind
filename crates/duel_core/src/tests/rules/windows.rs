//! Windows in whole fights: the same seed gives the same fight, windows included. The windows' rules: scenarios
//! `responses/`.

use super::*;

#[test]
fn same_seed_same_fight_with_windows() {
    let c = test_content();
    let play = |seed: u64| -> Vec<String> {
        let mut g = fight(c, "dirgewrought", "ringborn", seed, None).unwrap();
        bot::play_out(&mut g, &mut bot::Greedy, 2000, |_, _| {});
        g.log().to_vec()
    };
    for seed in 1..20 {
        assert_eq!(play(seed), play(seed));
    }
}
