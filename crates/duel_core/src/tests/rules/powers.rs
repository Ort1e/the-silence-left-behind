//! Whole fights: stepping mode plays the same fight, every reward card plays without a stuck state. The powers' rules:
//! scenarios `powers/`.

use super::*;

#[test]
fn stepping_plays_the_same_fight() {
    let c = test_content();
    for seed in 0..10 {
        let play = |stepping: bool| {
            let setup = Setup {
                stepping,
                add: vec![
                    "maestro_of_dust".into(),
                    "evening_verse".into(),
                    "regalia_clash".into(),
                ],
                ..Setup::default()
            };
            let mut g = fight_with(c, "dirgewrought", "ringborn", seed, &setup).unwrap();
            bot::play_out(&mut g, &mut bot::Greedy, 3000, |_, _| {});
            g.log().to_vec()
        };
        assert_eq!(play(false), play(true), "seed {seed}");
    }
}

#[test]
fn every_reward_card_plays_whole_fights() {
    let c = test_content();
    let setup = Setup {
        add: vec![
            "lyre_wraith".into(),
            "brass_lament".into(),
            "chalice_of_hush".into(),
            "heirs_of_ash".into(),
            "ash_remembers".into(),
            "regalia_clash".into(),
            "swell".into(),
            "knight".into(),
            "drowned_cantor".into(),
            "pipewraith".into(),
            "knell_golem".into(),
            "viol_shade".into(),
            "crown_of_ash".into(),
            "hollow_plate".into(),
            "aegis_of_hush".into(),
            "scepter_of_silence".into(),
            "wound_lullaby".into(),
            "maestro_of_dust".into(),
            "evening_verse".into(),
        ],
        powers: vec!["finale".into(), "interlude".into(), "cadenza".into()],
        ..Setup::default()
    };
    for seed in 0..100 {
        let mut g = fight_with(c, "dirgewrought", "ringborn", seed, &setup).unwrap();
        bot::play_out(&mut g, &mut bot::Greedy, bot::MAX_STEPS, |g, _| {
            assert!(
                !g.legal_actions().is_empty() || g.outcome.is_some(),
                "seed {seed}: no action"
            );
        });
        assert!(g.outcome.is_some(), "seed {seed}: never ends");
    }
}
