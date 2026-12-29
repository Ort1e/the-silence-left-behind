//! Archetype powers of a run: unlocking them, equipping them for a fight.

use super::*;
use crate::run::playable_doctrines;

#[test]
fn the_unlocks_come_in_order_then_stop() {
    let c = test_content();
    let all = every_unlock(c);
    let ids = ["finale", "interlude", "requiem"].map(|id| Unlock::Power(id.to_owned()));
    // A new save can't play Lychgate: it comes after the powers.
    let mut wanted = ids.to_vec();
    wanted.push(Unlock::Doctrine("lychgate".to_owned()));
    assert_eq!(all, wanted);
    assert_eq!(
        next_unlock(c, "dirgewrought", &ids[1..]),
        Some(ids[0].clone())
    );
}

#[test]
fn a_run_starts_with_the_starting_powers_only() {
    let c = test_content();
    for unlocked in [vec![], every_unlock(c)] {
        let run = Run::new_with(c, "dirgewrought", 3, &unlocked).unwrap();
        assert_eq!(run.powers, ["overture"]);
        assert_eq!(run.equipped, run.powers);
    }
}

#[test]
fn a_new_save_has_cadenza_to_give() {
    let c = test_content();
    let mut run = Run::new(c, "dirgewrought", 3).unwrap();
    assert_eq!(run.locked_powers(c), ["cadenza"], "unlocked by a new save");
    assert_eq!(run.unlock_power(c).as_deref(), Some("cadenza"));
    assert_eq!(run.unlock_power(c), None);
}

#[test]
fn events_give_the_unlocked_powers_then_run_out() {
    let c = test_content();
    let unlocked = &every_unlock(c)[..2];
    let mut firsts = std::collections::HashSet::new();
    for seed in 0..40 {
        let mut run = Run::new_with(c, "dirgewrought", seed, unlocked).unwrap();
        firsts.insert(run.unlock_power(c).unwrap());
        run.unlock_power(c).unwrap();
        run.unlock_power(c).unwrap();
        assert_eq!(run.unlock_power(c), None);
        assert_eq!(run.powers.len(), 4);
        assert!(!run.powers.contains(&"requiem".to_owned()), "not unlocked");
    }
    assert_eq!(firsts.len(), 3, "any unlocked power can come, Cadenza too");
}

/// A run of a save that has unlocked everything.
fn unlocked_run(c: &Content, seed: u64) -> Run {
    Run::new_with(c, "dirgewrought", seed, &every_unlock(c)).unwrap()
}

fn equipped_in(g: &Game) -> Vec<&str> {
    g.powers.iter().map(|p| p.id.as_str()).collect()
}

#[test]
fn an_unlocked_power_is_not_equipped() {
    let c = test_content();
    let mut run = unlocked_run(c, 3);
    run.unlock_power(c).unwrap();
    assert_eq!(run.equipped, ["overture"]);
    let node = next_fight(c, &mut run);
    let g = run.enter(c, node, false).unwrap();
    assert_eq!(equipped_in(&g), ["overture"]);
}

#[test]
fn the_equipped_powers_are_kept_from_fight_to_fight() {
    let c = test_content();
    let mut run = unlocked_run(c, 1);
    let new = run.unlock_power(c).unwrap();
    for both in [true, false] {
        let mut ids = vec![new.clone()];
        if both {
            ids.push("overture".to_owned());
        }
        let node = next_fight(c, &mut run);
        run.equip(c, &ids).unwrap();
        // The second fight doesn't choose again.
        for i in 0..2 {
            let node = if i == 0 {
                node
            } else {
                next_fight(c, &mut run)
            };
            let g = run.enter(c, node, false).unwrap();
            assert_eq!(equipped_in(&g), ids);
            assert!(run.equip(c, &ids).is_err(), "not during a fight");
            let life = run.start_life;
            run.finish(c, Outcome::Won, life).unwrap();
            assert!(run.equip(c, &ids).is_err(), "not during the reward");
            run.take(c, &[]).unwrap();
        }
    }
}

#[test]
fn equip_takes_owned_powers_up_to_the_loadout() {
    let c = test_content();
    let mut run = unlocked_run(c, 3);
    let locked = run.locked_powers(c)[0].clone();
    assert!(run.equip(c, &[locked]).is_err(), "not owned");
    assert!(run.equip(c, &[]).is_err(), "at least one");
    let twice = vec!["overture".to_owned(); 2];
    assert!(run.equip(c, &twice).is_err(), "twice the same");
    while run.unlock_power(c).is_some() {}
    let all = run.powers.clone();
    let max = c.rules.energy.loadout;
    assert!(run.equip(c, &all[..max + 1]).is_err(), "too many");
    assert_eq!(run.equipped, ["overture"], "a refusal changes nothing");
    run.equip(c, &all[1..=max]).unwrap();
    assert_eq!(run.equipped, all[1..=max]);
}

#[test]
fn the_next_doctrine_is_unlocked_when_a_new_save_cannot_play_it() {
    let mut c = test_content().clone();
    let mut open = c.clone();
    open.rules.doctrines_at_start = c.rules.doctrines.clone();
    let powers = every_unlock(&open);
    c.rules.doctrines_at_start = vec!["dirgewrought".to_owned()];
    let all = crate::run::unlock::every_unlock(&c, "dirgewrought");
    assert_eq!(
        all.len(),
        powers.len() + 1,
        "the Doctrine comes after the powers"
    );
    let lychgate = Unlock::Doctrine("lychgate".to_owned());
    assert_eq!(
        next_unlock(&c, "dirgewrought", &powers),
        Some(lychgate.clone())
    );
    assert!(Run::new_with(&c, "lychgate", 3, &powers).is_err());
    let mut won = powers;
    won.push(lychgate);
    assert!(Run::new_with(&c, "lychgate", 3, &won).is_ok());
    assert_eq!(next_unlock(&c, "dirgewrought", &won), None);
    assert_eq!(playable_doctrines(&c, &won), ["dirgewrought", "lychgate"]);
}

/// The power active when a fight ends starts the next one; a power no longer equipped falls back to the random one.
#[test]
fn the_power_you_end_a_fight_on_starts_the_next_fight() {
    let c = test_content();
    let mut run = Run::new(c, "dirgewrought", 1).unwrap();
    let loadout = c.rules.energy.loadout;
    assert!(loadout >= 2, "the loadout holds two powers");
    // The run starts with one power: own a second one.
    let extra = run
        .locked_powers(c)
        .into_iter()
        .next()
        .expect("a locked power");
    run.powers.push(extra);
    let owned: Vec<String> = run.powers.clone();
    run.equip(c, &owned[..2]).unwrap();
    let node = next_fight(c, &mut run);
    let g = run.enter(c, node, false).unwrap();
    let other = owned
        .iter()
        .find(|id| **id != g.current_power().unwrap().id)
        .unwrap()
        .clone();
    run.remember_power(Some(other.clone()));
    run.finish(c, Outcome::Won, run.start_life).unwrap();
    if let RunState::Reward(_) = run.state {
        run.take(c, &[0, 1]).unwrap();
    }
    for _ in 0..3 {
        let node = next_fight(c, &mut run);
        let g = run.enter(c, node, false).unwrap();
        assert_eq!(g.current_power().unwrap().id, other);
        run.remember_power(Some(other.clone()));
        run.finish(c, Outcome::Won, run.start_life).unwrap();
        if let RunState::Reward(_) = run.state {
            run.take(c, &[0, 1]).unwrap();
        }
    }
    // Survives a save.
    let save = run.save().expect("on the map");
    let back = ron::from_str::<crate::run::RunSave>(&ron::to_string(&save).unwrap())
        .unwrap()
        .restore(c)
        .unwrap();
    assert_eq!(back.last_power.as_deref(), Some(other.as_str()));
}

#[test]
fn a_fight_starts_on_the_marked_power_else_on_the_basic_one() {
    let c = test_content();
    for seed in 0..8 {
        let mut run = unlocked_run(c, seed);
        run.unlock_power(c).unwrap();
        let owned = run.powers.clone();
        // The order brought doesn't count: unmarked, the basic one starts.
        let other_first = [owned[1].clone(), owned[0].clone()];
        run.equip(c, &other_first).unwrap();
        assert_eq!(run.starting_power(c), Some(owned[0].clone()));
        run.start_on(&owned[1]).unwrap();
        let node = next_fight(c, &mut run);
        let g = run.clone().enter(c, node, false).unwrap();
        assert_eq!(g.current_power().unwrap().id, owned[1]);
        // The marked one left out: the basic one again.
        run.equip(c, &owned[..1]).unwrap();
        assert!(run.start_on(&owned[1]).is_err(), "not equipped");
        let g = run.enter(c, node, false).unwrap();
        assert_eq!(g.current_power().unwrap().id, owned[0]);
    }
}
