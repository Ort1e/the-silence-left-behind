//! The run: map generation, reward flow, the chest floor, whole runs played by the bot.
//! The binder and levels: `binder.rs`; life: `life.rs`; from one biome to the next: `biome.rs`; the choice of the rest site: `campfire.rs`; the race against Mirror Bot: `challenge.rs`; the chest floor: `chest.rs`; event nodes: `event.rs`; what events give: `outcomes.rs`; removed cards: `remove.rs`; powers: `power.rs`; seeding: `seed.rs`; memory shards: `shards.rs`; saved runs: `save.rs`; cards met: `met.rs`; offers: `reward.rs`.

mod binder;
mod biome;
mod campfire;
mod challenge;
mod chest;
mod elites;
mod enemy;
mod event;
mod event_costs;
mod event_pages;
mod life;
mod matchup;
mod met;
mod outcomes;
mod pools;
mod power;
mod remove;
mod reward;
mod save;
mod seed;
mod shards;
mod shop;
mod theater_events;
mod upgrade;

use super::*;
use crate::run::{EventStep, Map, NodeKind, NodeRef, Run, RunState, Unlock, next_unlock};

#[test]
fn map_is_deterministic_and_connected() {
    let c = test_content();
    for seed in 0..200 {
        let map = Map::generate(c, seed).unwrap();
        assert_eq!(map, Map::generate(c, seed).unwrap());
        assert_eq!(map.floors.len(), c.rules.map.floors + 1);
        let boss = map.boss_floor();
        assert_eq!(map.floors[boss].len(), 1);
        assert_eq!(map.floors[boss][0].kind, NodeKind::Boss);
        // Every node leads up, and every node above the bottom is reached from below.
        for f in 0..boss {
            for n in &map.floors[f] {
                let ok = if c.rules.map.chest_floor == Some(f) {
                    n.kind == NodeKind::Chest
                } else if c.rules.map.rest_floor == Some(f) {
                    n.kind == NodeKind::Rest
                } else {
                    matches!(
                        n.kind,
                        NodeKind::Fight | NodeKind::Elite | NodeKind::Event | NodeKind::Reminder
                    )
                };
                assert!(ok, "seed {seed}: floor {f} has a {:?}", n.kind);
                assert_eq!(n.enemy.is_empty(), !n.kind.fights());
                assert!(!n.next.is_empty(), "seed {seed}: dead end on floor {f}");
                assert!(n.next.iter().all(|&i| i < map.floors[f + 1].len()));
            }
            for i in 0..map.floors[f + 1].len() {
                assert!(
                    map.floors[f].iter().any(|n| n.next.contains(&i)),
                    "seed {seed}: floor {} node {i} unreachable",
                    f + 1
                );
            }
        }
        assert!(map.floors[0].len() <= c.rules.map.paths.min(c.rules.map.width));
    }
}

#[test]
fn every_path_has_its_fights_and_events_a_middle_chest_and_one_rest_before_the_boss() {
    let c = test_content();
    for seed in 0..200 {
        let map = Map::generate(c, seed).unwrap();
        for start in 0..map.floors[0].len() {
            for path in paths_from(&map, (0, start)) {
                let count = |k: NodeKind| path.iter().filter(|x| **x == k).count();
                assert_eq!(path.len(), 13, "seed {seed}: 12 floors and the boss");
                let (fights, events, reminders) = (
                    count(NodeKind::Fight) + count(NodeKind::Elite),
                    count(NodeKind::Event),
                    count(NodeKind::Reminder),
                );
                let (event_min, event_max) = c.rules.map.events;
                assert!(
                    (event_min..=event_max).contains(&events)
                        && reminders <= c.rules.map.reminders.1,
                    "seed {seed}: {fights} fights, {events} events, {reminders} Reminders in {path:?}"
                );
                assert_eq!(fights + events + reminders, 10, "seed {seed}: {path:?}");
                assert_eq!(count(NodeKind::Chest), 1, "seed {seed}: {path:?}");
                assert_eq!(count(NodeKind::Rest), 1, "seed {seed}: {path:?}");
                assert_eq!(path[(path.len() - 2) / 2], NodeKind::Chest);
                assert_eq!(path[path.len() - 2..], [NodeKind::Rest, NodeKind::Boss]);
            }
        }
    }
}

#[test]
fn win_offers_a_reward_and_take_adds_cards() {
    let c = test_content();
    let mut run = Run::new(c, "dirgewrought", 9).unwrap();
    assert_eq!(run.powers, ["overture"]);
    assert!(
        run.enter(c, (1, 0), false).is_err(),
        "floor 1 isn't reachable yet"
    );
    let node = next_fight(c, &mut run);
    let _ = run.enter(c, node, false).unwrap();
    assert!(run.choices().is_empty());
    run.end_fight(c, Outcome::Won, c.rules.player_life_points, None)
        .unwrap();
    let RunState::Reward(offer) = run.state.clone() else {
        panic!("a win gives a reward");
    };
    assert_eq!(offer.len(), c.rules.reward.offered);
    assert!(
        run.take(c, &[0, 1, 2]).is_err(),
        "at most {}",
        c.rules.reward.picks
    );
    let starter = run.deck(c).len();
    // Fewer cards than that, or none, are fine too.
    for n in 0..2 {
        let mut other = run.clone();
        other.take(c, &[0, 1][..n]).unwrap();
        assert_eq!((other.cards.len(), &other.state), (n, &RunState::Map));
    }
    run.take(c, &[0, 1]).unwrap();
    assert_eq!(run.cards.len(), 2);
    assert_eq!(run.deck(c).len(), starter + 2);
    assert!(offer[..2].iter().all(|id| run.deck(c).contains(id)));
    assert_eq!(run.state, RunState::Map);
    assert_eq!(run.floors_cleared(), node.0 + 1);
    // The next choices are the node's links one floor up.
    let next = run.choices();
    assert!(!next.is_empty() && next.iter().all(|n| n.0 == node.0 + 1));
    // The reward cards are in the next fight's deck.
    let node = next_fight(c, &mut run);
    let deck = run.deck(c).len();
    let g = run.enter(c, node, false).unwrap();
    let base = fight(c, "dirgewrought", "ringborn", 1, None).unwrap();
    // An event on the way can take or give cards.
    let events = run.cards.len() - run.removed.len();
    assert_eq!(cards_owned(&g), cards_owned(&base) + events);
    assert_eq!(cards_owned(&g), deck);
}

/// Every card the player has in the fight, wherever it is.
fn cards_owned(g: &Game) -> usize {
    let p = &g.board.player;
    p.deck.len()
        + p.hand.len()
        + p.graveyard.len()
        + p.banished.len()
        + p.vestiges.len()
        + p.monsters.iter().flatten().count()
        + p.spell_traps.iter().flatten().count()
        + p.field_spell.iter().count()
}

#[test]
fn a_loss_ends_the_run() {
    let c = test_content();
    let mut run = Run::new(c, "dirgewrought", 3).unwrap();
    let node = next_fight(c, &mut run);
    let _ = run.enter(c, node, false).unwrap();
    run.end_fight(c, Outcome::Lost, 0, None).unwrap();
    assert_eq!(run.state, RunState::Lost);
    assert!(run.choices().is_empty());
    assert!(run.end_fight(c, Outcome::Won, 0, None).is_err());
}

#[test]
fn bot_runs_end_and_are_deterministic() {
    let c = test_content();
    let extra_max = c.rules.deck.vestiges_max;
    for seed in 0..5 {
        let run = bot_run(c, seed);
        let again = bot_run(c, seed);
        assert_eq!(run.state, again.state, "seed {seed}");
        assert_eq!(run.cards, again.cards, "seed {seed}");
        assert_eq!(run.relics, again.relics, "seed {seed}");
        if run.floors_cleared() > c.rules.map.chest_floor.unwrap_or(usize::MAX) {
            // An event can give one more.
            assert!(
                run.relics.len() >= 2,
                "seed {seed}: the starter and one chest per path"
            );
        }
        let extra = run
            .cards
            .iter()
            .filter(|id| c.cards.get(c.cards.id(id)).kind.is_vestige())
            .count();
        assert!(extra <= extra_max, "seed {seed}: Vestiges over the cap");
        if run.state == RunState::Won {
            assert_eq!(run.floors_cleared(), run.map.floors.len());
        }
    }
}

#[test]
fn fights_below_chest_start_with_scaled_enemy_life() {
    let c = test_content();
    let pct = c.biome(0).unwrap().enemy_life_percent(0) as i32;
    assert!(pct < 100, "the first floor is meant to start gentler");
    let chest = c.rules.map.chest_floor.unwrap();
    let mut run = Run::new(c, "dirgewrought", 2).unwrap();
    let early = (0..run.map.floors[0].len())
        .map(|i| (0, i))
        .find(|&n| run.map.node(n).unwrap().kind == NodeKind::Fight)
        .unwrap();
    let early_enemy = &run.map.node(early).unwrap().enemy.clone();
    let full_lp = c.enemy(early_enemy).unwrap().life_points;
    let early_game = run.enter(c, early, false).unwrap();
    assert_eq!(early_game.board.enemy.life_points, full_lp * pct / 100);

    let mut checked = false;
    'seeds: for seed in 0..30 {
        let mut later = Run::new(c, "dirgewrought", seed).unwrap();
        for f in 0..=chest {
            let Some(&n) = later.choices().first() else {
                continue 'seeds;
            };
            let kind = later.map.node(n).unwrap().kind;
            match kind {
                NodeKind::Chest => {
                    later.open_chest(c, n).unwrap();
                    later.leave_chest().unwrap();
                }
                NodeKind::Rest => {
                    later.open_rest(n).unwrap();
                    later.rest(c).unwrap();
                    later.leave_rest().unwrap();
                }
                NodeKind::Event => visit_event(c, &mut later, n),
                NodeKind::Reminder => visit_reminder(c, &mut later, n),
                NodeKind::Fight | NodeKind::Elite | NodeKind::Boss => {
                    let g = later.enter(c, n, false).unwrap();
                    let (outcome, life) = bot_fight(g);
                    later.end_fight(c, outcome, life, None).unwrap();
                    if let RunState::Reward(_) = &later.state {
                        later.take(c, &[]).unwrap();
                    }
                }
            }
            if f == chest {
                break;
            }
        }
        if later.state == RunState::Map
            && let Some(&fight_node) = later
                .choices()
                .iter()
                .find(|&&n| later.map.node(n).unwrap().kind == NodeKind::Fight)
        {
            let enemy_id = later.map.node(fight_node).unwrap().enemy.clone();
            let ranked = c.rules.ranks.bonus(later.rank(c, fight_node));
            let life = c.enemy(&enemy_id).unwrap().life_points;
            let curve = c
                .biome(later.biome)
                .unwrap()
                .enemy_life_percent(fight_node.0);
            let expected = life * curve as i32 / 100 * (100 + ranked.life_percent) as i32 / 100;
            let late_game = later.enter(c, fight_node, false).unwrap();
            assert_eq!(late_game.board.enemy.life_points, expected);
            checked = true;
            break;
        }
    }
    assert!(checked, "no seed reached a fight past the chest");
}
