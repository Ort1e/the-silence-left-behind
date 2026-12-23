//! The inventory: powers stay equipped, and can be changed before the first move of a fight.

use super::*;

/// A run of a class with two powers, on its map.
fn run_with_two_powers() -> Session {
    let mut s = Session::new(test_content().clone(), None);
    s.setup.seed = "20".into();
    s.start_run();
    let run = s.flow.run_mut().expect("run");
    run.powers.truncate(1);
    run.equipped.truncate(1);
    run.unlockable = vec!["requiem".to_owned()];
    let _ = run.unlock_power(&s.content).expect("a power");
    s
}

fn on(s: &Session) -> Vec<String> {
    let on = s.power_choices().iter().filter(|p| p.on);
    on.map(|p| p.id.clone()).collect()
}

/// Ticks exactly the powers of `ids`.
fn tick(s: &mut Session, ids: &[String]) {
    for i in 0..s.power_choices().len() {
        let p = &s.power_choices()[i];
        if p.on != ids.contains(&p.id) {
            s.toggle_power(i);
        }
    }
}

fn first_fight(s: &mut Session) {
    while s.screen != Screen::Fight {
        let node = s.flow.run().expect("run").choices()[0];
        s.pick_node(node);
        match s.screen {
            Screen::Event => play_event(s),
            Screen::Chest => s.leave_chest(),
            Screen::Shop => s.leave_shop(),
            _ => {}
        }
    }
}

#[test]
fn powers_stay_equipped_from_fight_to_fight() {
    let mut s = run_with_two_powers();
    s.open_inventory();
    assert_eq!(s.screen, Screen::Inventory);
    assert_eq!(on(&s), ["overture"], "the new one isn't equipped");
    let new = s
        .power_choices()
        .iter()
        .find(|p| !p.on)
        .expect("a power")
        .id
        .clone();
    tick(&mut s, std::slice::from_ref(&new));
    s.confirm_inventory();
    assert_eq!(s.screen, Screen::Map);
    first_fight(&mut s);
    let g = s.bout.game().expect("a fight");
    assert!(g.powers().iter().all(|p| p.id == new) && g.powers().len() == 1);
    // Back leaves a valid choice made.
    s.win_fight(i32::MAX);
    s.take_rewards();
    s.open_inventory();
    assert_eq!(on(&s), [new], "kept for the next fight");
    tick(&mut s, &[]);
    s.confirm_inventory();
    assert_eq!(s.screen, Screen::Inventory, "no power: refused");
    assert!(s.error.is_some());
    s.leave_inventory();
    assert_eq!(s.screen, Screen::Map);
}

#[test]
fn powers_change_before_the_first_move_only() {
    let mut s = run_with_two_powers();
    first_fight(&mut s);
    let hand = s.bout.game().expect("a fight").player().hand.clone();
    let seed = s.bout.record().expect("record").seed;
    assert!(s.can_change_powers());
    s.change_powers();
    assert_eq!(s.screen, Screen::Inventory);
    assert!(s.bout.game().is_none());
    let new = s
        .power_choices()
        .iter()
        .find(|p| !p.on)
        .expect("a power")
        .id
        .clone();
    tick(&mut s, std::slice::from_ref(&new));
    s.confirm_inventory();
    assert_eq!(s.screen, Screen::Fight);
    let g = s.bout.game().expect("a fight");
    assert!(g.powers().iter().all(|p| p.id == new) && g.powers().len() == 1);
    assert_eq!(g.player().hand, hand, "the same opening hand");
    assert_eq!(s.bout.record().expect("record").seed, seed);
    // One move made: too late.
    while s.bout.busy() {
        s.next();
    }
    s.apply(0);
    assert!(s.error.is_none(), "{:?}", s.error);
    assert!(!s.can_change_powers());
    s.change_powers();
    assert_eq!(s.screen, Screen::Fight);
}
