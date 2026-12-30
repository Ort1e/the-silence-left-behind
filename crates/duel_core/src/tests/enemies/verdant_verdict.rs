//! Verdant Verdict, the boss: The Verdict from the start, its return, the Guardian's turn.

use super::*;

fn boss(seed: u64) -> Game {
    fight(
        test_content(),
        "dirgewrought",
        "verdant_verdict",
        seed,
        Some(true),
    )
    .unwrap()
}

#[test]
fn it_starts_with_the_verdict_and_its_own_life() {
    let g = boss(1);
    let verdict = id(&g, "vv_the_verdict");
    assert_eq!(g.board.enemy.field_spell.as_ref().unwrap().card, verdict);
    assert_eq!(g.board.enemy.life_points, 12000);
    assert_eq!(g.attack_toll(Who::Enemy), 300);
    assert_eq!(g.attack_toll(Who::Player), 0);
}

#[test]
fn a_destroyed_verdict_comes_back_from_turn_4_only() {
    for seed in 0..20 {
        let mut g = boss(seed);
        g.board.enemy.field_spell = None;
        // The other spells of its pools are left out, to see when this one is played.
        for p in &mut g.enemy_ai.def_mut().pools {
            p.spells.retain(|s| s == "vv_the_verdict");
            p.monsters.clear();
            p.traps.clear();
            p.opening = None;
        }
        while g.enemy_ai.turns < 4 {
            assert!(
                g.board.enemy.field_spell.is_none(),
                "turn {}",
                g.enemy_ai.turns
            );
            g.board.player.hand.clear();
            g.apply(PlayerAction::EndTurn).unwrap();
            run_out_windows(&mut g);
            answer_prompts(&mut g, None);
        }
        assert!(
            g.board.enemy.field_spell.is_some(),
            "seed {seed}: {:?}",
            g.log()
        );
    }
}

#[test]
fn the_guardian_never_comes_before_turn_7() {
    let mut met = 0;
    for seed in 0..60 {
        let mut g = boss(seed);
        // Its life also calls the next phase early: the clock alone is checked here.
        g.enemy_ai.def_mut().acts_at_life.clear();
        crate::bot::play_out(
            &mut g,
            &mut crate::bot::Greedy,
            crate::bot::MAX_STEPS,
            |_, _| {},
        );
        assert!(g.outcome.is_some(), "seed {seed}: the fight never ends");
        let log = g.log();
        let at = log.iter().position(|l| l.contains("Verdant Guardian"));
        if let Some(at) = at {
            met += 1;
            let turns = log[..at].iter().filter(|l| l.starts_with("--- Enemy"));
            assert!(turns.count() >= 7, "seed {seed}");
        }
    }
    assert!(met > 0, "the Guardian is never played");
}
