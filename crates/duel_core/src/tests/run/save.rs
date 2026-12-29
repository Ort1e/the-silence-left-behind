//! Saved runs: written, read back, refused when they don't fit the content.

use super::*;
use crate::run::RunSave;

fn text(save: &RunSave) -> String {
    ron::to_string(save).expect("written")
}

fn read(text: &str) -> RunSave {
    ron::from_str(text).expect("read")
}

/// The run as it goes on after being written and read back.
fn again(c: &Content, run: &Run) -> Run {
    let save = run.save().expect("on the map");
    read(&text(&save)).restore(c).expect("restored")
}

fn same(a: &Run, b: &Run) {
    assert_eq!(format!("{a:?}"), format!("{b:?}"));
}

/// Goes to the first reachable node and is back on the map (or over).
fn step(c: &Content, run: &mut Run) {
    let node = run.choices()[0];
    match run.map.node(node).expect("a node").kind {
        NodeKind::Chest => {
            run.open_chest(c, node).unwrap();
            run.take_chest_relic()
                .unwrap_or_else(|_| run.leave_chest().unwrap());
        }
        NodeKind::Rest => {
            run.open_rest(node).unwrap();
            run.rest(c).unwrap();
            run.leave_rest().unwrap();
        }
        NodeKind::Event => {
            visit_event(c, run, node);
        }
        NodeKind::Reminder => visit_reminder(c, run, node),
        NodeKind::Fight | NodeKind::Elite | NodeKind::Boss => {
            run.enter(c, node, false).unwrap();
            run.finish(c, Outcome::Won, run.start_life / 2).unwrap();
            if let RunState::Reward(offer) = &run.state {
                let picks = c.rules.reward.picks.min(offer.len());
                run.take(c, &(0..picks).collect::<Vec<_>>()).unwrap();
            }
        }
    }
    if matches!(run.state, RunState::Event(_)) {
        run.leave_event(c).unwrap();
    }
}

#[test]
fn a_restored_run_goes_on_the_same() {
    let c = test_content();
    for seed in 0..10 {
        let mut run = Run::new(c, "dirgewrought", seed).unwrap();
        let mut steps = 0;
        while run.state == RunState::Map {
            let mut other = again(c, &run);
            same(&run, &other);
            step(c, &mut run);
            step(c, &mut other);
            same(&run, &other);
            steps += 1;
        }
        assert_eq!(steps, run.map.floors.len(), "seed {seed}");
        assert!(run.save().is_none(), "only on the map");
    }
}

#[test]
fn a_committed_run_has_one_choice() {
    let c = test_content();
    for seed in 0..10 {
        let mut run = Run::new(c, "dirgewrought", seed).unwrap();
        while run.state == RunState::Map {
            let node = *run.choices().last().expect("a choice");
            let mut save = run.save().expect("on the map");
            save.commit(node);
            let mut back = read(&text(&save)).restore(c).expect("restored");
            assert_eq!(back.choices(), [node]);
            step(c, &mut back);
            if back.state == RunState::Map {
                let next = &back.map.node(node).expect("a node").next;
                let all: Vec<NodeRef> = next.iter().map(|&i| (node.0 + 1, i)).collect();
                assert_eq!(back.choices(), all, "free again");
            }
            run = back;
        }
    }
}

#[test]
fn a_save_that_does_not_fit_is_refused() {
    let c = test_content();
    let mut run = Run::new(c, "dirgewrought", 3).unwrap();
    for _ in 0..3 {
        step(c, &mut run);
    }
    let good = run.save().expect("on the map");
    assert!(good.restore(c).is_ok());
    type Break = fn(&mut Run);
    let breaks: &[(&str, Break)] = &[
        ("class", |r| r.archetype = "nobody".into()),
        ("card", |r| r.cards.push("nothing".into())),
        ("removed", |r| r.removed.push("nothing".into())),
        ("power", |r| r.powers.push("nothing".into())),
        ("equipped", |r| r.equipped.clear()),
        ("relic", |r| r.relics.push("nothing".into())),
        ("no life", |r| r.start_life = 0),
        ("too much life", |r| r.start_life = 1_000_000),
        ("path out of the map", |r| r.path.push((90, 90))),
        ("path that jumps", |r| {
            let _ = r.path.remove(0);
        }),
        ("no map", |r| r.map.floors.clear()),
        ("empty floor", |r| r.map.floors[5].clear()),
        ("link to nothing", |r| r.map.floors[0][0].next.push(99)),
        ("dead end", |r| r.map.floors[0][0].next.clear()),
        ("column", |r| r.map.floors[0][0].column = 99),
        ("no boss", |r| {
            let _ = r.map.floors.pop();
        }),
        ("enemy", |r| {
            let top = r.map.boss_floor();
            r.map.floors[top][0].enemy = "nobody".into();
        }),
        ("event", |r| {
            let mut nodes = r.map.floors.iter_mut().flatten();
            let event = nodes.find(|n| n.kind == NodeKind::Event);
            event.expect("an event").event = "nothing".into();
        }),
    ];
    for (what, f) in breaks {
        let mut bad = run.clone();
        f(&mut bad);
        let save = read(&text(&bad.save().expect("on the map")));
        assert!(save.restore(c).is_err(), "{what}");
    }
    let mut away = good.clone();
    away.commit((0, 0));
    assert!(away.restore(c).is_err(), "committed to a floor behind");
    let rng = text(&good);
    let at = rng.find("rng:").expect("rng");
    let end = at + rng[at..].find(',').expect("a comma");
    let dead = format!("{}rng:(0){}", &rng[..at], &rng[end..]);
    assert!(read(&dead).restore(c).is_err(), "dead random numbers");
}

#[test]
fn a_saved_card_gone_from_the_game_is_replaced() {
    let c = test_content();
    let mut run = Run::new(c, "lychgate", 3).unwrap();
    run.cards.push("long_wake".into());
    assert_eq!(again(c, &run).cards, ["barred_way"]);
}
