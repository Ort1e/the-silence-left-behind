//! A run played or walked up to where the picture is.

use client::state::Fight;
use client::target::{Go, RunGo, SetupGo, Target};
use presenter::{Screen, Session};

/// A run's first fight, with two of the class's relics.
pub(super) fn relics(fight: &mut Fight) {
    start_run(&mut fight.session);
    let s = &mut fight.session;
    let class = &s.content.archetypes[0];
    let run = s.flow.run_mut().expect("a run");
    // The run starts with one already: a relic held twice is refused at the fight.
    for r in class.relics.iter().filter(|r| r.implemented()) {
        if run.relics.len() < 2 && !run.relics.contains(&r.id) {
            run.relics.push(r.id.clone());
        }
    }
    to_first_fight(fight);
}

/// A new run, on its map.
pub(super) fn start_run(s: &mut Session) {
    s.open_menu();
    s.setup.seed = "42".into();
    s.start_run();
}

/// On the map, goes on to the first fight: the first floors can hold events.
pub(super) fn to_first_fight(fight: &mut Fight) {
    while fight.session.screen != Screen::Fight {
        match fight.session.screen {
            Screen::Map => {
                let run = fight.session.flow.run();
                let node = run.map(|r| r.choices()[0]).expect("a node");
                fight.click(Target::Screen(Go::Run(RunGo::Node(node))));
            }
            Screen::Event => skip_event(fight),
            _ => fight.click(Target::Screen(Go::Setup(SetupGo::StartFight))),
        }
    }
}

/// `map:<n>`: n floors up the map, without playing them; `map:<n>:1`: in the second biome.
pub(super) fn walk_map(s: &mut Session, floors: Option<&str>, biome: usize) {
    let floors = floors.and_then(|n| n.parse().ok()).unwrap_or(0);
    let content = &s.content;
    if let Some(run) = s.flow.run_mut() {
        if biome > 0 {
            run.biome = biome;
            let map = duel_core::run::Map::generate_biome(content, run.seed, biome);
            run.map = map.expect("a map");
        }
        for _ in 0..floors {
            if let Some(&next) = run.choices().first() {
                run.path.push(next);
            }
        }
    }
}

/// The last choice of the event, with the first card if it asks for one.
pub(super) fn skip_event(fight: &mut Fight) {
    fight.click(Target::Screen(Go::Run(RunGo::EventChoice(1))));
    if pick_card(fight) {
        fight.click(Target::Screen(Go::Run(RunGo::TakeCard)));
    }
    fight.click(Target::Screen(Go::Run(RunGo::Leave)));
}

/// Picks the first card on offer. False if there is none.
pub(super) fn pick_card(fight: &mut Fight) -> bool {
    let mut all = 0..fight.session.content.cards.cards.len();
    let offered = all.find(|&c| fight.session.card_offers(c));
    if let Some(c) = offered {
        fight.click(Target::Screen(Go::Run(RunGo::PickCard(c))));
    }
    offered.is_some()
}

/// Goes through the run until `fights` fights are over, back on the map.
pub(super) fn walk(fight: &mut Fight, fights: usize) {
    let mut done = 0;
    while done < fights || fight.session.screen != Screen::Map {
        let s = &mut fight.session;
        match s.screen {
            Screen::Map => {
                let node = s.flow.run().map(|r| r.choices()[0]).expect("a node");
                fight.click(Target::Screen(Go::Run(RunGo::Node(node))));
            }
            Screen::Event => skip_event(fight),
            Screen::Chest | Screen::Rest => fight.click(Target::Screen(Go::Run(RunGo::Leave))),
            Screen::Reward => s.take_rewards(),
            Screen::Fight => {
                while let Some(g) = s.bout.game().filter(|g| g.outcome().is_none()) {
                    if g.busy() {
                        s.next();
                        continue;
                    }
                    let i = duel_core::bot::pick(g);
                    s.apply(i);
                }
                s.continue_run();
                done += 1;
            }
            _ => return,
        }
    }
}
