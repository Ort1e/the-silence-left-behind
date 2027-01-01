//! Saved runs: written, read back, refused when they don't fit the content.

use super::*;
use crate::run::{Choice, EventStep, RunSave, TrailStep};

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
            run.end_fight(c, Outcome::Won, run.start_life / 2, None)
                .unwrap();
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

/// The game closed at this moment off the map: the map save with the committed `node`, and the `steps`
/// since, through the file format, bring the run back where it is.
fn closed_at(c: &Content, map: &Run, node: NodeRef, steps: &[TrailStep], run: &Run) {
    let mut save = map.save().expect("the map save");
    save.commit(node);
    let save = read(&text(&save));
    let text = ron::to_string(steps).expect("the steps written");
    let steps: Vec<TrailStep> = ron::from_str(&text).expect("the steps read");
    let back = save
        .restore_steps(c, &steps)
        .expect("restored with its steps");
    same(run, &back);
}

/// One node played through, recording the steps since the map; at each moment off the map the game could
/// be closed, and it comes back where it was. Returns how many such moments there were.
fn visit(c: &Content, run: &mut Run, map: &Run) -> usize {
    let node = run.choices()[0];
    let kind = run.map.node(node).expect("a node").kind;
    let mut since: Vec<TrailStep> = Vec::new();
    let mut closed = 0;
    match kind {
        NodeKind::Chest => {
            since.push(TrailStep::Do(Choice::Node(node)));
            run.open_chest(c, node).unwrap();
            closed_at(c, map, node, &since, run);
            closed += 1;
            let step = if run.take_chest_relic().is_ok() {
                TrailStep::Do(Choice::TakeRelic)
            } else {
                run.leave_chest().unwrap();
                TrailStep::Do(Choice::LeaveChest)
            };
            since.push(step);
            closed_at(c, map, node, &since, run);
            closed += 1;
        }
        NodeKind::Rest => {
            since.push(TrailStep::Do(Choice::Node(node)));
            run.open_rest(node).unwrap();
            closed_at(c, map, node, &since, run);
            closed += 1;
            since.push(TrailStep::Do(Choice::Rest));
            run.rest(c).unwrap();
            closed_at(c, map, node, &since, run);
            closed += 1;
            since.push(TrailStep::Do(Choice::LeaveRest));
            run.leave_rest().unwrap();
        }
        NodeKind::Event => {
            since.push(TrailStep::Do(Choice::Node(node)));
            run.open_event(node).unwrap();
            closed_at(c, map, node, &since, run);
            closed += 1;
            while matches!(&run.state, RunState::Event(e) if e.step != EventStep::Done) {
                let i = run.safe_event_choices(c)[0];
                since.push(TrailStep::Do(Choice::EventChoice(i)));
                run.choose_event(c, i).unwrap();
                answer_event_steps(c, run, &mut since);
            }
            since.push(TrailStep::Do(Choice::LeaveEvent));
            run.leave_event(c).unwrap();
            if matches!(run.state, RunState::Reward(_)) {
                since.push(TrailStep::Do(Choice::Take(Vec::new())));
                run.take(c, &[]).unwrap();
            }
            closed_at(c, map, node, &since, run);
            closed += 1;
        }
        NodeKind::Reminder => {
            since.push(TrailStep::Do(Choice::Node(node)));
            run.open_reminder(c, node).unwrap();
            closed_at(c, map, node, &since, run);
            closed += 1;
            since.push(TrailStep::Do(Choice::LeaveReminder));
            run.leave_reminder().unwrap();
        }
        NodeKind::Fight | NodeKind::Elite | NodeKind::Boss => {
            closed += fight_visit(c, run, map, node, &mut since);
        }
    }
    closed
}

/// A fight node: the going to it isn't a step, so closed during the fight the run comes back on the map
/// before it, with its life and its enemy unchanged; once won, the end is a step and the run comes back on
/// the reward. Returns how many moments off the map were checked.
fn fight_visit(
    c: &Content,
    run: &mut Run,
    map: &Run,
    node: NodeRef,
    since: &mut Vec<TrailStep>,
) -> usize {
    run.enter(c, node, false).unwrap();
    let mut save = map.save().expect("the map save");
    save.commit(node);
    let back = read(&text(&save)).restore(c).expect("restored");
    assert_eq!(back.state, RunState::Map);
    assert_eq!(back.choices(), [node]);
    assert_eq!(back.start_life, map.start_life);
    assert_eq!(
        back.map.node(node).map(|n| &n.enemy),
        map.map.node(node).map(|n| &n.enemy)
    );
    let mut closed = 0;
    let life = run.start_life / 2;
    since.push(TrailStep::fought(Outcome::Won, life, None));
    run.end_fight(c, Outcome::Won, life, None).unwrap();
    closed_at(c, map, node, since, run);
    closed += 1;
    if let RunState::Reward(offer) = &run.state {
        let picks = c.rules.reward.picks.min(offer.len());
        since.push(TrailStep::Do(Choice::Take((0..picks).collect())));
        run.take(c, &(0..picks).collect::<Vec<_>>()).unwrap();
        closed_at(c, map, node, since, run);
        closed += 1;
    }
    closed
}

/// The event's card questions, each answered with the first card and recorded as its step.
fn answer_event_steps(c: &Content, run: &mut Run, since: &mut Vec<TrailStep>) {
    loop {
        let RunState::Event(e) = &run.state else {
            return;
        };
        let card = match &e.step {
            EventStep::Remove => run.removable(c)[0],
            EventStep::Swap => run.swappable(c)[0],
            EventStep::Copy => run.copyable(c)[0],
            EventStep::Staple(offer) | EventStep::Rare(offer) => offer[0],
            EventStep::SwapOffer { cards, .. } => cards[0],
            EventStep::Choose | EventStep::Done => return,
        };
        since.push(TrailStep::Do(Choice::EventCard(card)));
        run.event_card(c, card).unwrap();
    }
}

#[test]
fn closed_off_the_map_the_run_comes_back_where_it_was() {
    let c = test_content();
    for seed in 0..6 {
        let mut run = Run::new(c, "dirgewrought", seed).unwrap();
        let mut closed = 0;
        while run.state == RunState::Map {
            let map = run.clone();
            closed += visit(c, &mut run, &map);
        }
        assert!(
            closed >= 3,
            "seed {seed}: {closed} moments off the map checked"
        );
    }
}
