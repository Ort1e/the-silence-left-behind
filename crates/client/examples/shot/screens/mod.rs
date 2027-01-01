//! Walks the game to the screen a picture is of.

mod elite;
mod over;
mod place;
mod walk;

use client::state::Fight;
use client::target::{Go, NavGo, OverGo, RunGo, Target};
use over::over_the_game;
pub use over::{book, book_asked, book_step};
use place::put_stop;
use presenter::Session;
use walk::{pick_card, relics, start_run, to_first_fight, walk, walk_map};

/// Puts another screen on.
pub fn screen(fight: &mut Fight, mode: &str) {
    if let Some(at) = mode.strip_prefix("elite:") {
        elite::elite(fight, at);
        return;
    }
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
        "travelers",
        "levels",
        "firstpiece",
        "reset",
        "setup",
        "map",
        "traveler",
        "mappoint",
        "reward",
        "deckpanel",
        "chest",
        "shop",
        "bossgear",
        "sell",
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
    // `firstpiece`: a run that has just set out is at its stop already.
    if mode != "firstpiece" {
        put_stop(&mut fight.session, mode, named);
    }
    // `mappoint`: the map with a point waiting.
    if mode == "mappoint" {
        if let Some(run) = fight.session.flow.run_mut() {
            run.stats.points = 1;
        }
        fight.session.screen = presenter::Screen::Map;
    }
    if mode == "map" {
        walk_map(&mut fight.session, named, choice);
    }
    if mode == "sell" {
        fight.click(Target::Screen(Go::Run(RunGo::SellGear)));
    }
    // `traveler`: points to place; `traveler:pick`: steps reached and a stat picked; `traveler:gear`: a piece picked.
    if mode == "traveler" {
        traveler_as(&mut fight.session, named);
    }
    if mode == "loadout" {
        loadout(fight);
    }
    act_on_stop(fight, mode);
    if mode == "choose" {
        fight.click(Target::Screen(Go::Run(RunGo::EventChoice(choice))));
    }
}

/// The traveler's page as `named` asks: `pick`, `gear` or `tree`.
fn traveler_as(s: &mut Session, named: Option<&str>) {
    traveler(s, named == Some("pick"));
    if named == Some("tree") {
        tree(s);
    }
    if named == Some("gear") {
        if let Some(run) = s.flow.run_mut() {
            place::give_gear(run);
        }
        s.pick_piece(3);
    }
}

/// A run's first fight, gear worn and in the bag, a point waiting.
pub(super) fn traveler_in_fight(fight: &mut Fight) {
    start_run(&mut fight.session);
    if let Some(run) = fight.session.flow.run_mut() {
        place::give_gear(run);
        run.stats.points = 1;
    }
    to_first_fight(fight);
}

/// The traveler's page of a run with points.
fn traveler(s: &mut Session, pick: bool) {
    if let Some(run) = s.flow.run_mut() {
        run.stats.points = 2;
        if pick {
            (run.stats.vigor, run.stats.focus, run.stats.memory) = (6, 3, 3);
        }
    }
    s.open_traveler();
    if pick {
        s.pick_stat(presenter::Stat::Memory);
    }
}

/// The Power tree with every power, Focus reached and Vigor not quite, a branch picked.
fn tree(s: &mut Session) {
    if let Some(run) = s.flow.run_mut() {
        let class = s.content.archetype(&run.archetype);
        run.powers = class.map_or_else(Vec::new, |a| {
            a.powers.iter().map(|p| p.id.clone()).collect()
        });
        (run.stats.focus, run.stats.memory) = (3, 0);
    }
    s.open_tree();
    s.pick_branch(1);
}

/// Every level open and half of each binder recorded, some of it tempered.
pub(super) fn fill_binders(s: &mut Session) {
    let c = s.content.clone();
    for class in &c.rules.doctrines {
        let found = c.gear.iter().filter(|g| c.finds(class, g));
        let pieces = found.step_by(2).zip([0, 1, 2].into_iter().cycle());
        let binder = duel_core::run::Binder {
            pieces: pieces.map(|(g, t)| (g.id.clone(), t)).collect(),
            level: c.rules.ranks.levels,
            starting: Vec::new(),
        };
        s.keeper.save.progress.binders.insert(class.clone(), binder);
    }
}

/// Everything found, and nothing looked at yet.
pub(super) fn all_new(s: &mut Session) {
    s.unlock_everything();
    let progress = &mut s.keeper.save.progress;
    progress.fresh.found = progress.seen.clone();
    let binders = progress.binders.iter();
    let gear = binders.map(|(class, b)| (class.clone(), b.pieces.keys().cloned().collect()));
    progress.fresh.gear = gear.collect();
}

/// A new run, seen from where `mode` starts.
fn start_for(s: &mut Session, mode: &str) {
    // A new run asks about the tutorial until it is done.
    s.keeper.save.progress.tutorial_done = true;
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
        "travelers" => {
            let lychgate = duel_core::run::Unlock::Doctrine("lychgate".into());
            s.keeper.save.progress.unlocked.push(lychgate);
            let best = duel_core::run::challenge::RunResult {
                won: false,
                floors: 14,
                life: 0,
            };
            s.keeper
                .save
                .progress
                .best
                .insert("dirgewrought".into(), best);
            s.open_new_run();
        }
        "levels" => {
            fill_binders(s);
            s.open_new_run();
        }
        "firstpiece" => {
            fill_binders(s);
            s.setup.seed = "42".into();
            s.start_run();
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
