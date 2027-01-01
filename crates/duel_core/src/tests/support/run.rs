//! Runs played for tests: bot fights, events answered, the walk to the next fight, whole bot runs.

use crate::run::{EventStep, Map, NodeKind, NodeRef, Run, RunState, Unlock};
use crate::*;

/// Plays the fight with the bot until it ends: the outcome and the player's life left.
pub(in crate::tests) fn bot_fight(mut g: Game) -> (Outcome, i32) {
    bot::play_out(&mut g, &mut bot::Greedy, bot::MAX_STEPS, |_, _| {});
    (
        g.outcome.expect("fight never ends"),
        g.board.player.life_points,
    )
}

/// Plays the event `node` (the first choice that doesn't lose the run; first cards) and leaves it.
/// Walks through a Reminder without buying anything.
pub(in crate::tests) fn visit_reminder(c: &Content, run: &mut Run, node: NodeRef) {
    run.open_reminder(c, node).unwrap();
    run.leave_reminder().unwrap();
}

pub(in crate::tests) fn visit_event(c: &Content, run: &mut Run, node: NodeRef) {
    run.open_event(node).unwrap();
    while matches!(&run.state, RunState::Event(e) if e.step != EventStep::Done) {
        let i = run.safe_event_choices(c)[0];
        run.choose_event(c, i).unwrap();
        answer_event(c, run);
    }
    run.leave_event(c).unwrap();
    if matches!(run.state, RunState::Reward(_)) {
        run.take(c, &[]).unwrap();
    }
}

/// Everything a save can unlock with Dirgewrought.
pub(in crate::tests) fn every_unlock(c: &Content) -> Vec<Unlock> {
    crate::run::unlock::every_unlock(c, "dirgewrought")
}

/// Answers the event's card questions, if it asks some.
pub(in crate::tests) fn answer_event(c: &Content, run: &mut Run) {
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
        run.event_card(c, card).unwrap();
    }
}

/// Walks up through chests and rest sites (always the first choice) to the next fight node.
pub(in crate::tests) fn next_fight(c: &Content, run: &mut Run) -> NodeRef {
    loop {
        let node = run.choices()[0];
        match run.map.node(node).unwrap().kind {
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
            NodeKind::Fight | NodeKind::Elite | NodeKind::Boss => return node,
        }
    }
}

/// Copies of the enemies under other names, enough for paths of fights only.
pub(in crate::tests) fn more_enemies(c: &mut Content) {
    for e in c.enemies.clone() {
        let id = format!("{}_again", e.id);
        let biome = &mut c.biomes[0];
        let list = if e.boss {
            &mut biome.bosses
        } else {
            &mut biome.enemies
        };
        list.push(id.clone());
        c.enemies.push(content::EnemyDef { id, ..e });
    }
}

/// Plays a whole run: first reachable node, bot fights, first reward slots, chests opened.
pub(in crate::tests) fn bot_run(c: &Content, seed: u64) -> Run {
    let mut run = Run::new(c, "dirgewrought", seed).unwrap();
    for _ in 0..100 {
        match &run.state {
            RunState::Map => {
                let node = run.choices()[0];
                match run.map.node(node).unwrap().kind {
                    NodeKind::Chest => run.open_chest(c, node).unwrap(),
                    NodeKind::Rest => {
                        run.open_rest(node).unwrap();
                        run.rest(c).unwrap();
                    }
                    NodeKind::Event => visit_event(c, &mut run, node),
                    NodeKind::Reminder => visit_reminder(c, &mut run, node),
                    NodeKind::Fight | NodeKind::Elite | NodeKind::Boss => {
                        let g = run.enter(c, node, false).unwrap();
                        let (outcome, life) = bot_fight(g);
                        run.end_fight(c, outcome, life, None).unwrap();
                    }
                }
            }
            RunState::Reward(offer) => {
                let slots: Vec<usize> = (0..c.rules.reward.picks.min(offer.len())).collect();
                run.take(c, &slots).unwrap();
            }
            RunState::Chest(_) => run
                .take_chest_relic()
                .unwrap_or_else(|_| run.leave_chest().unwrap()),
            RunState::Rest(_) => run.leave_rest().unwrap(),
            RunState::Shop(_) => run.leave_reminder().unwrap(),
            RunState::Event(_) => unreachable!("visit_event leaves it"),
            RunState::Upgrade(_) => run.upgrade(c, 0).unwrap(),
            RunState::Gear(_) => run.take_gear(c, Some(0)).unwrap(),
            RunState::Won | RunState::Lost => return run,
            RunState::Fight => unreachable!("finish is called right after the fight"),
        }
    }
    panic!("seed {seed}: run never ends");
}

/// The node kinds of every path from `at` up to the boss.
pub(in crate::tests) fn paths_from(map: &Map, at: (usize, usize)) -> Vec<Vec<NodeKind>> {
    let node = map.node(at).unwrap();
    if node.kind == NodeKind::Boss {
        return vec![vec![node.kind]];
    }
    node.next
        .iter()
        .flat_map(|&i| paths_from(map, (at.0 + 1, i)))
        .map(|rest| std::iter::once(node.kind).chain(rest).collect())
        .collect()
}
