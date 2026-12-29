//! Event nodes: where they are on the map, entering and leaving them.

use std::collections::{HashMap, HashSet};

use super::*;

fn kinds(map: &Map) -> Vec<Vec<NodeKind>> {
    map.floors
        .iter()
        .map(|f| f.iter().map(|n| n.kind).collect())
        .collect()
}

/// Is a floor split between fights and events?
fn mixed(floor: &[NodeKind]) -> bool {
    floor.contains(&NodeKind::Event) && floor.contains(&NodeKind::Fight)
}

#[test]
fn events_are_spread_at_random() {
    let c = test_content();
    let seeds = 200;
    let mut layouts = HashSet::new();
    let mut totals = HashSet::new();
    let mut floors_with_events = HashSet::new();
    let (mut maps_mixed, mut maps_with_both) = (0, 0);
    for seed in 0..seeds {
        let map = Map::generate(c, seed).unwrap();
        let kinds = kinds(&map);
        maps_mixed += usize::from(kinds.iter().any(|f| mixed(f)));
        for (f, floor) in kinds.iter().enumerate() {
            if floor.contains(&NodeKind::Event) {
                floors_with_events.insert(f);
            }
        }
        let on_paths: HashSet<usize> = (0..map.floors[0].len())
            .flat_map(|i| paths_from(&map, (0, i)))
            .map(|p| p.iter().filter(|k| **k == NodeKind::Event).count())
            .collect();
        maps_with_both += usize::from(on_paths.len() > 1);
        totals.extend(on_paths);
        layouts.insert(format!("{kinds:?}"));
    }
    assert_eq!(totals, HashSet::from([3, 4]));
    assert_eq!(
        floors_with_events,
        HashSet::from([0, 1, 2, 3, 4, 6, 7, 8, 9, 10]),
        "events can be on every floor but the chest, the rest site and the boss"
    );
    assert!(layouts.len() > 190, "{} layouts", layouts.len());
    assert!(maps_mixed > 160, "{maps_mixed} maps mix a floor");
    assert!(
        maps_with_both > 100,
        "{maps_with_both} maps have paths with 3 and with 4 events"
    );
}

/// Panics if a path from `at` meets an event twice; `met`: the events before it.
fn check_no_repeat(map: &Map, at: NodeRef, met: &[&str], label: &str) {
    let n = map.node(at).unwrap();
    let mut met = met.to_vec();
    if n.kind == NodeKind::Event {
        assert!(
            !met.contains(&n.event.as_str()),
            "{label}: {} twice",
            n.event
        );
        met.push(&n.event);
    }
    for &i in &n.next {
        check_no_repeat(map, (at.0 + 1, i), &met, label);
    }
}

#[test]
fn no_path_meets_an_event_twice() {
    let c = test_content();
    let mut held: HashMap<String, usize> = HashMap::new();
    for seed in 0..1000 {
        let map = Map::generate(c, seed).unwrap();
        for i in 0..map.floors[0].len() {
            check_no_repeat(&map, (0, i), &[], &format!("seed {seed}"));
        }
        for n in map.floors.iter().flatten() {
            assert_eq!(n.kind == NodeKind::Event, c.event(&n.event).is_some());
            if n.kind == NodeKind::Event {
                *held.entry(n.event.clone()).or_default() += 1;
            }
        }
    }
    let total: usize = held.values().sum();
    assert_eq!(held.len(), 11);
    for (event, n) in held {
        let share = n as f64 / total as f64;
        assert!((0.06..0.13).contains(&share), "{event}: {share}");
    }
}

#[test]
fn a_map_needs_enough_events() {
    let mut c = test_content().clone();
    c.events.truncate(3);
    let short = (0..50).filter(|&s| Map::generate(&c, s).is_err()).count();
    assert!(short > 0, "some maps have 4 events on a path");
    c.events = test_content().events.clone();
    c.events.truncate(4);
    assert!((0..50).all(|s| Map::generate(&c, s).is_ok()));
}

#[test]
fn events_only_replace_fights() {
    let mut c = test_content().clone();
    more_enemies(&mut c);
    let mut plain = c.clone();
    plain.rules.map.events = (0, 0);
    plain.rules.map.reminders = (0, 0);
    for seed in 0..50 {
        let a = Map::generate(&c, seed).unwrap();
        let b = Map::generate(&plain, seed).unwrap();
        for (na, nb) in a.floors.iter().flatten().zip(b.floors.iter().flatten()) {
            assert_eq!((na.column, &na.next), (nb.column, &nb.next), "seed {seed}");
            if matches!(na.kind, NodeKind::Event | NodeKind::Reminder) {
                assert!(nb.kind.fights() && na.enemy.is_empty(), "seed {seed}");
            } else {
                // The enemies are drawn after the events.
                assert_eq!(na.kind.fights(), nb.kind.fights(), "seed {seed}");
            }
        }
    }
}

#[test]
fn an_event_has_no_fight_then_the_map() {
    let c = test_content();
    let (mut run, node) = (0..50)
        .find_map(|seed| {
            let run = Run::new(c, "dirgewrought", seed).unwrap();
            let is_event = |n: &NodeRef| run.map.node(*n).unwrap().kind == NodeKind::Event;
            let node = run.choices().into_iter().find(is_event)?;
            Some((run, node))
        })
        .expect("a map starting with an event");
    assert!(run.enter(c, node, false).is_err(), "an event has no fight");
    assert!(run.open_chest(c, node).is_err() && run.open_rest(node).is_err());
    assert!(run.leave_event(c).is_err(), "not open yet");
    run.open_event(node).unwrap();
    assert!(run.choices().is_empty());
    assert!(run.leave_event(c).is_err(), "a choice to make first");
    assert!(run.event_card(c, 0).is_err() && run.event_back().is_err());
    assert!(run.choose_event(c, 4).is_err(), "no such choice");
    run.choose_event(c, 1).unwrap();
    assert!(run.choose_event(c, 0).is_err(), "one choice only");
    answer_event(c, &mut run);
    run.leave_event(c).unwrap();
    assert_eq!((&run.state, run.floors_cleared()), (&RunState::Map, 1));
    assert!(run.choices().iter().all(|n| n.0 == 1));
}
