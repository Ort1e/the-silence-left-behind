//! A chest floor: one real relic, then the map; a chest never repeats a relic.

use super::*;

/// Walks a run to the chest floor, winning every fight and taking the first reward slots.
fn run_to_chest(c: &Content, seed: u64) -> Run {
    let mut run = Run::new(c, "dirgewrought", seed).unwrap();
    loop {
        let node = run.choices()[0];
        match run.map.node(node).unwrap().kind {
            NodeKind::Chest => return run,
            NodeKind::Rest => {
                run.open_rest(node).unwrap();
                run.rest(c).unwrap();
                run.leave_rest().unwrap();
                continue;
            }
            NodeKind::Event => {
                visit_event(c, &mut run, node);
                continue;
            }
            NodeKind::Reminder => {
                visit_reminder(c, &mut run, node);
                continue;
            }
            NodeKind::Fight | NodeKind::Elite | NodeKind::Boss => {}
        }
        let _ = run.enter(c, node, false).unwrap();
        run.end_fight(c, Outcome::Won, c.rules.player_life_points, None)
            .unwrap();
        run.take(c, &[0, 1]).unwrap();
    }
}

#[test]
fn a_chest_gives_one_real_relic_then_the_map() {
    let c = test_content();
    for seed in 0..20 {
        let mut run = run_to_chest(c, seed);
        let node = run.choices()[0];
        assert!(run.enter(c, node, false).is_err(), "a chest has no fight");
        assert!(run.leave_chest().is_err(), "not open yet");
        run.open_chest(c, node).unwrap();
        let RunState::Chest(Some(id)) = run.state.clone() else {
            panic!("seed {seed}: the chest gives a relic");
        };
        let r = c.relic("dirgewrought", &id).unwrap();
        assert!(
            !r.draft && r.effect.is_some(),
            "seed {seed}: {id} is a draft"
        );
        assert_eq!(run.relics, ["mourners_bell"], "offered, not owned yet");
        assert!(run.choices().is_empty());
        run.take_chest_relic().unwrap();
        assert_eq!(run.relics, ["mourners_bell", id.as_str()]);
        assert_eq!(run.state, RunState::Map);
        assert_eq!(run.floors_cleared(), node.0 + 1);
        // The relic is in the next fight.
        let next = next_fight(c, &mut run);
        let g = run.enter(c, next, false).unwrap();
        assert_eq!(g.relics().len(), 2);
        assert_eq!(g.relics()[1].id, id);
    }
}

#[test]
fn a_refused_chest_relic_stays_in_the_pool() {
    let c = test_content();
    for seed in 0..20 {
        let mut run = run_to_chest(c, seed);
        let node = run.choices()[0];
        run.open_chest(c, node).unwrap();
        let RunState::Chest(Some(id)) = run.state.clone() else {
            panic!("seed {seed}: the chest offers a relic");
        };
        run.leave_chest().unwrap();
        assert_eq!(run.state, RunState::Map);
        assert_eq!(run.relics, ["mourners_bell"], "seed {seed}: refused");
        assert!(run.take_chest_relic().is_err(), "nothing offered any more");
        // Another chest can still offer the refused relic.
        let mut again = run.clone();
        again.state = RunState::Chest(Some(id.clone()));
        again.take_chest_relic().unwrap();
        assert_eq!(again.relics, ["mourners_bell", id.as_str()]);
    }
}

#[test]
fn a_chest_never_repeats_a_relic() {
    let c = test_content();
    let real = c
        .archetype("dirgewrought")
        .unwrap()
        .relics
        .iter()
        .chain(&c.relics)
        .filter(|r| r.implemented() && !r.event_only && r.id != "mourners_bell")
        .count();
    let mut run = run_to_chest(c, 1);
    let node = run.choices()[0];
    let snapshot = run.clone();
    // Open the same chest again and again from the saved state, owning more each time.
    for owned in 0..=real {
        let mut r = snapshot.clone();
        r.relics = run.relics.clone();
        r.open_chest(c, node).unwrap();
        let RunState::Chest(found) = r.state.clone() else {
            unreachable!()
        };
        if owned == real {
            assert_eq!(found, None, "no relic left");
        } else {
            let id = found.unwrap();
            assert!(!run.relics.contains(&id), "{id} twice");
            run.relics.push(id);
        }
    }
}
