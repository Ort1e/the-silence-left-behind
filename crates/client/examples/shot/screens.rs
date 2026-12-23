//! Walks the game to the screen a picture is of.

use client::features::report::Exported;
use client::state::Fight;
use client::target::{Go, NavGo, OverGo, RunGo, SetupGo, Target};
use duel_core::run::{EventState, EventStep, RestStep, RunState, Shelf, ShopStock};
use presenter::{Screen, Session};

/// Puts another screen on.
pub fn screen(fight: &mut Fight, mode: &str) {
    if over_the_game(fight, mode) {
        return;
    }
    match mode {
        "relics" => relics(fight),
        // The journal on the map, after a few nodes (fights played by the bot).
        "runlog" => {
            fight.session.open_menu();
            fight.session.setup.seed = "42".into();
            fight.session.start_run();
            walk(fight, 3);
            fight.click(Target::Screen(Go::Over(OverGo::Log)));
        }
        // The menu itself: answer the analytics prompt so the menu is pictured.
        "menu" => {
            stop(fight, mode);
            fight.click(Target::Screen(Go::Nav(NavGo::AnalyticsDecline)));
        }
        _ => stop(fight, mode),
    }
}

/// The screens that open over the menu or the fight as it is. False if `mode` is none of them.
fn over_the_game(fight: &mut Fight, mode: &str) -> bool {
    match mode {
        // The options from the menu, or over the fight: the pause.
        "options" | "pause" => {
            if mode == "options" {
                fight.session.open_menu();
            }
            fight.click(Target::Screen(Go::Nav(NavGo::Options)));
        }
        // Every release from the menu's version, or the news shown once after an update (since 0.1.0 here).
        "notes" | "news" => {
            fight.session.open_menu();
            fight.click(Target::Screen(Go::Nav(NavGo::Notes)));
            fight.session.pages.set_news(mode == "news");
        }
        // The help from Options > Touch.
        "help" => help(fight),
        "maphelp" => {
            screen(fight, "map");
            help(fight);
        }
        // The Tools panel over the fight.
        "tools" => fight.click(Target::Screen(Go::Over(OverGo::RunMenu))),
        "report" | "reportsaved" => report(fight, mode),
        "touchhint" => fight.finger_touched(),
        "collection" => {
            fight.session.open_menu();
            fight.click(Target::Screen(Go::Nav(NavGo::Collection)));
        }
        _ => {
            let Some(asked) = mode.strip_prefix("guide") else {
                return false;
            };
            guide(fight, asked);
        }
    }
    true
}

/// How the game works, over the menu: `guide`, or `guide<n>` for its n-th section from 0.
fn guide(fight: &mut Fight, asked: &str) {
    fight.session.open_menu();
    fight.click(Target::Screen(Go::Nav(NavGo::Guide)));
    let section = asked.parse().unwrap_or(0);
    fight.click(Target::Screen(Go::Nav(NavGo::GuideSection(section))));
}

fn help(fight: &mut Fight) {
    fight.click(Target::Screen(Go::Nav(NavGo::Options)));
    fight.click(Target::Screen(Go::Nav(NavGo::Controls)));
}

/// The report over the menu, then once saved over the fight.
fn report(fight: &mut Fight, mode: &str) {
    if mode == "report" {
        fight.session.open_menu();
    } else {
        fight.click(Target::Screen(Go::Over(OverGo::RunMenu)));
    }
    fight.click(Target::Screen(Go::Over(OverGo::Report)));
    if mode == "reportsaved" {
        let path = "/home/player/.local/share/the-silence-left-behind/reports/";
        let path = format!("{path}report-2026-11-29-140312.txt");
        fight.exported(Exported::Saved(path));
    }
}

/// A run's first fight, with two of the class's relics.
fn relics(fight: &mut Fight) {
    fight.session.open_menu();
    fight.session.setup.seed = "42".into();
    fight.session.start_run();
    let s = &mut fight.session;
    let class = &s.content.archetypes[0];
    let ids = class.relics.iter().filter(|r| r.implemented()).take(2);
    let ids: Vec<String> = ids.map(|r| r.id.clone()).collect();
    s.flow.run_mut().expect("a run").relics.extend(ids);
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

/// A stop of a run, or the menu around one.
fn stop(fight: &mut Fight, mode: &str) {
    let s = &mut fight.session;
    if mode == "error" {
        s.bout.drop_game();
        s.error = Some("An error, for the picture.".into());
    }
    if ![
        "menu",
        "newrun",
        "reset",
        "setup",
        "map",
        "reward",
        "deckpanel",
        "chest",
        "shop",
        "loadout",
        "rest",
        "prepare",
        "rested",
        "event",
        "remove",
        "staple",
        "result",
        "upgrade",
        "over",
        "rundeck",
        "fightdeck",
        "fightlog",
    ]
    .contains(&mode)
    {
        return;
    }
    start_for(&mut fight.session, mode);
    if ["fightdeck", "fightlog"].contains(&mode) {
        over_first_fight(fight, mode);
        return;
    }
    put_stop(&mut fight.session, mode);
    if mode == "loadout" {
        loadout(fight);
    }
    act_on_stop(fight, mode);
}

/// A new run, seen from where `mode` starts.
fn start_for(s: &mut Session, mode: &str) {
    match mode {
        "menu" => {
            s.setup.seed = "42".into();
            s.start_run();
            s.open_menu();
        }
        "newrun" | "reset" => {
            s.setup.seed = "42".into();
            s.start_run();
            s.open_menu();
            if mode == "newrun" {
                s.open_new_run();
            } else {
                s.ask_reset();
            }
        }
        "setup" => s.open_setup(),
        _ => {
            s.open_menu();
            s.setup.seed = "42".into();
            s.start_run();
        }
    }
}

/// The run's first fight, and what `mode` opens over it.
fn over_first_fight(fight: &mut Fight, mode: &str) {
    // The first floors can hold events.
    while fight.session.screen != Screen::Fight {
        let run = fight.session.flow.run();
        let node = run.map(|r| r.choices()[0]).expect("a node");
        fight.click(Target::Screen(Go::Run(RunGo::Node(node))));
        if fight.session.screen == Screen::Event {
            skip_event(fight)
        }
    }
    let go = match mode {
        "fightlog" => Go::Over(OverGo::Log),
        _ => Go::Over(OverGo::Deck),
    };
    fight.click(Target::Screen(go));
}

/// Moves the run to the stop `mode` names, without playing to it.
fn put_stop(s: &mut Session, mode: &str) {
    if let Some(mut run) = s.flow.run().cloned() {
        let cards = s.content.cards.cards.iter().enumerate();
        let pool = RunState::Reward(
            cards
                .filter(|(_, d)| !d.draft)
                .map(|(i, _)| i)
                .take(5)
                .collect(),
        );
        let relic = s
            .content
            .archetype(&run.archetype)
            .and_then(|a| a.relics.first());
        let (state, screen) = match mode {
            "reward" | "deckpanel" => (pool, Screen::Reward),
            "chest" => (RunState::Chest(relic.map(|r| r.id.clone())), Screen::Chest),
            "shop" => {
                run.shards = 90;
                let stock = shop_stock(s, relic.map(|r| r.id.clone()));
                (RunState::Shop(stock), Screen::Shop)
            }
            "rest" | "prepare" | "rested" => {
                run.start_life = 600;
                (RunState::Rest(RestStep::Choose), Screen::Rest)
            }
            "event" | "remove" | "staple" | "result" => {
                run.start_life = 600;
                (RunState::Event(event(mode)), Screen::Event)
            }
            "upgrade" => {
                let offer = run.upgrades(&s.content);
                s.flow.set_picked(vec![1]);
                (RunState::Upgrade(offer), Screen::Upgrade)
            }
            "over" => {
                // What a win of a save with a locked class would tell.
                s.flow
                    .set_unlocked(Some(duel_core::run::Unlock::Doctrine("lychgate".into())));
                (RunState::Won, Screen::RunOver)
            }
            _ => (RunState::Map, Screen::Map),
        };
        (run.state, s.screen) = (state, screen);
        s.flow.set_run(Some(run));
    }
}

/// The inventory screen, from the map, with a power unlocked.
fn loadout(fight: &mut Fight) {
    let s = &mut fight.session;
    let _ = s.flow.run().cloned().map(|mut run| {
        let _ = run.unlock_power(&s.content);
        s.flow.set_run(Some(run));
    });
    fight.click(Target::Screen(Go::Run(RunGo::Inventory)));
}

/// The clicks that bring a stop to the state `mode` names.
fn act_on_stop(fight: &mut Fight, mode: &str) {
    if mode == "result" {
        fight.click(Target::Screen(Go::Run(RunGo::EventChoice(0))));
    }
    if mode == "rested" {
        fight.click(Target::Screen(Go::Run(RunGo::Rest)));
    }
    if ["remove", "staple", "prepare"].contains(&mode) {
        let first = match mode {
            "prepare" => Go::Run(RunGo::Prepare),
            _ => Go::Run(RunGo::EventChoice(0)),
        };
        fight.click(Target::Screen(first));
        let all = 0..fight.session.content.cards.cards.len();
        let offered = all.into_iter().find(|&c| fight.session.card_offers(c));
        if let Some(c) = offered {
            fight.click(Target::Screen(Go::Run(RunGo::PickCard(c))));
        }
    }
    if mode == "reward" {
        fight.click(Target::Screen(Go::Run(RunGo::Reward(1))));
    }
    if mode == "deckpanel" || mode == "rundeck" {
        fight.click(Target::Screen(Go::Over(OverGo::Deck)));
    }
}

fn event(mode: &str) -> EventState {
    let id = match mode {
        "remove" => "forgotten_offering",
        "staple" => "last_campsite",
        "result" => "old_passage",
        _ => "hollow_well",
    };
    EventState {
        event: id.into(),
        step: EventStep::Choose,
        gains: vec![],
    }
}

/// The last choice of the event, with the first card if it asks for one.
fn skip_event(fight: &mut Fight) {
    fight.click(Target::Screen(Go::Run(RunGo::EventChoice(1))));
    let all = 0..fight.session.content.cards.cards.len();
    let offered = all.into_iter().find(|&c| fight.session.card_offers(c));
    if let Some(c) = offered {
        fight.click(Target::Screen(Go::Run(RunGo::PickCard(c))));
        fight.click(Target::Screen(Go::Run(RunGo::TakeCard)));
    }
    fight.click(Target::Screen(Go::Run(RunGo::Leave)));
}

/// Goes through the run until `fights` fights are over, back on the map.
fn walk(fight: &mut Fight, fights: usize) {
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

/// Shelves to look at, without walking to a Reminder.
fn shop_stock(s: &Session, relic: Option<String>) -> ShopStock {
    let cards = s.content.cards.cards.iter().enumerate();
    let cards = cards.filter(|(_, d)| !d.draft).skip(8).take(5);
    ShopStock {
        cards: cards
            .enumerate()
            .map(|(n, (card, _))| Shelf {
                card,
                price: [40, 65, 100, 40, 65][n],
                neutral: n > 2,
            })
            .collect(),
        relic: relic.map(|id| (id, 140)),
    }
}
