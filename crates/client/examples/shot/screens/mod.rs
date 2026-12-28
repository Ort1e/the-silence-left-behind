//! Walks the game to the screen a picture is of.

mod over;
mod place;
mod walk;

use client::state::Fight;
use client::target::{Go, NavGo, OverGo, RunGo, Target};
use over::over_the_game;
use place::put_stop;
use presenter::Session;
use walk::{pick_card, relics, start_run, to_first_fight, walk, walk_map};

/// Puts another screen on.
pub fn screen(fight: &mut Fight, mode: &str) {
    if over_the_game(fight, mode) {
        return;
    }
    match mode {
        "relics" => relics(fight),
        // The journal on the map, after a few nodes (fights played by the bot).
        "runlog" => {
            start_run(&mut fight.session);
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

/// A stop of a run, or the menu around one.
fn stop(fight: &mut Fight, asked: &str) {
    // `event:<id>` and `choose:<id>:<n>` name their event.
    let mut parts = asked.split(':');
    let mode = parts.next().unwrap_or(asked);
    let named = parts.next();
    let choice = parts.next().and_then(|n| n.parse().ok()).unwrap_or(0);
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
        "choose",
        "roll",
        "remove",
        "staple",
        "result",
        "upgrade",
        "over",
        "lost",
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
    put_stop(&mut fight.session, mode, named);
    if mode == "map" {
        walk_map(&mut fight.session, named, choice);
    }
    if mode == "loadout" {
        loadout(fight);
    }
    act_on_stop(fight, mode);
    if mode == "choose" {
        fight.click(Target::Screen(Go::Run(RunGo::EventChoice(choice))));
    }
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
        _ => start_run(s),
    }
}

/// The run's first fight, and what `mode` opens over it.
fn over_first_fight(fight: &mut Fight, mode: &str) {
    to_first_fight(fight);
    let go = match mode {
        "fightlog" => Go::Over(OverGo::Log),
        _ => Go::Over(OverGo::Deck),
    };
    fight.click(Target::Screen(go));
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
        pick_card(fight);
    }
    if mode == "reward" {
        fight.click(Target::Screen(Go::Run(RunGo::Reward(1))));
    }
    if mode == "deckpanel" || mode == "rundeck" {
        fight.click(Target::Screen(Go::Over(OverGo::Deck)));
    }
}
