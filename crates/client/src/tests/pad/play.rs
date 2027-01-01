//! Whole fights where every move is made with the controller, and every stop of whole runs.

use super::super::kit::walk_run;
use super::walk::{choose, go, spots};
use super::*;
use crate::state::Step;
use crate::target::{Go, NavGo, RunGo};
use crate::tests::kit::all_reached;
use crate::tests::{start, targets};
use duel_core::PlayerAction;
use duel_core::run::{NodeKind, RunState};
use presenter::{Intent, Screen};
use std::ops::ControlFlow;

/// The first of these that is on screen.
fn pick(app: &mut App, pad: Entity, wanted: &[Target], label: &str) {
    let mut on: Vec<Target> = spots(app).iter().map(|s| s.target).collect();
    let mut found = wanted.iter().find(|t| on.contains(t));
    if found.is_none() {
        // A prompt that just opened spawns its cards on the next frames.
        frames(app, 4);
        on = spots(app).iter().map(|s| s.target).collect();
        found = wanted.iter().find(|t| on.contains(t));
    }
    let t = found.unwrap_or_else(|| panic!("{label}: none of {wanted:?} in {on:?}"));
    choose(app, pad, *t);
}

/// The bot's action, with the controller.
fn act(app: &mut App, pad: Entity, chosen: &PlayerAction, label: &str) {
    let (intent, before) = {
        let f = fight(app);
        let g = f.game().expect("a fight");
        (Intent::of(g, chosen), g.log().len())
    };
    let done = |app: &mut App| {
        let f = fight(app);
        let g = f.game().expect("a fight");
        f.over()
            || f.session.bout.busy()
            || !g.legal_actions().contains(chosen)
            || g.log().len() > before
    };
    let sources = targets(&fight(app), intent.source);
    pick(app, pad, &sources, label);
    if done(app) {
        return;
    }
    if !fight(app).verb_buttons().is_empty() {
        choose(app, pad, Target::Verb(intent.verb));
    }
    for p in &intent.picks {
        if done(app) {
            return;
        }
        let picked = fight(app)
            .picking
            .selection()
            .is_some_and(|s| s.picks().contains(p));
        if !picked {
            let at = targets(&fight(app), *p);
            pick(app, pad, &at, label);
        }
    }
    if !done(app) {
        choose(app, pad, Target::Confirm);
    }
    assert!(done(app), "{label}: {chosen:?} isn't played");
}

#[test]
fn a_controller_plays_whole_fights() {
    let c = test_content();
    for (n, enemy) in c.enemies.iter().map(|e| e.id.clone()).enumerate() {
        if n % 3 != 0 {
            continue;
        }
        let label = enemy.clone();
        let start = start(c, &enemy, 1, true);
        let (mut app, pad) = laid_out(Fight::new(c.clone(), start, true).instant());
        press(&mut app, pad, GamepadButton::DPadDown);
        let mut steps = 0;
        while !fight(&mut app).over() {
            steps += 1;
            assert!(steps < 2000, "{label}: never ends");
            if fight(&mut app).session.bout.busy() {
                press(&mut app, pad, GamepadButton::RightTrigger2);
                continue;
            }
            let chosen = {
                let f = fight(&mut app);
                let g = f.game().expect("a fight");
                duel_core::choose(g, &g.legal_actions())
            };
            act(&mut app, pad, &chosen, &format!("{label}, step {steps}"));
            if steps % 11 == 0 {
                all_reached(&mut app, &label);
            }
        }
        frames(&mut app, 4);
        // The end panel, then the board under it, then another fight.
        all_reached(&mut app, "end");
        choose(&mut app, pad, Target::LookAtBoard);
        choose(&mut app, pad, Target::NewFight);
        assert!(!fight(&mut app).over());
    }
}

/// The bot wins or loses the fight on screen: only the stops between fights are of interest here.
fn fast_forward(app: &mut App) {
    let mut steps = 0;
    while !fight(app).over() {
        steps += 1;
        assert!(steps < 5000, "never ends");
        let mut f = fight(app);
        if f.session.bout.busy() {
            f.click(Target::Next);
            continue;
        }
        let g = f.game().expect("a fight");
        let i = duel_core::bot::pick(g);
        f.play(Step::Act(i));
    }
    frames(app, 4);
}

/// Takes the stop on screen with the controller.
fn stop(app: &mut App, pad: Entity, seed: u64) {
    let screen = fight(app).session.screen;
    match screen {
        Screen::Map => {
            let f = fight(app);
            let run = f.session.flow.run().expect("a run");
            // Anything but one more fight.
            let choices = run.choices();
            let other = |&&n: &&_| {
                let kind = run.map.node(n).map(|n| n.kind);
                kind != Some(NodeKind::Fight)
            };
            let node = *choices.iter().find(other).unwrap_or(&choices[0]);
            go(app, pad, Go::Run(RunGo::Node(node)));
        }
        Screen::Fight => {
            fast_forward(app);
            assert_ne!(
                fight(app).session.screen,
                Screen::Fight,
                "it goes on by itself"
            );
        }
        Screen::Reward => {
            go(app, pad, Go::Run(RunGo::Reward(0)));
            go(app, pad, Go::Run(RunGo::Take));
        }
        Screen::Gear => {
            go(app, pad, Go::Run(RunGo::Found(0)));
            go(app, pad, Go::Run(RunGo::Take));
        }
        Screen::Upgrade => {
            go(app, pad, Go::Run(RunGo::Upgrade(0)));
            go(app, pad, Go::Run(RunGo::Take));
        }
        Screen::Chest => {
            let keep = if fight(app).can(Go::Run(RunGo::TakeRelic)) {
                Go::Run(RunGo::TakeRelic)
            } else {
                Go::Run(RunGo::Leave)
            };
            go(app, pad, keep);
        }
        Screen::Shop => go(app, pad, Go::Run(RunGo::LeaveShop)),
        Screen::Rest => {
            if fight(app).can(Go::Run(RunGo::Rest)) && seed.is_multiple_of(2) {
                go(app, pad, Go::Run(RunGo::Rest));
            } else if fight(app).can(Go::Run(RunGo::Prepare)) {
                go(app, pad, Go::Run(RunGo::Prepare));
                all_reached(app, "swap list");
                take_card(app, pad);
                all_reached(app, "swap offer");
                take_card(app, pad);
            }
            if fight(app).can(Go::Run(RunGo::Leave)) {
                go(app, pad, Go::Run(RunGo::Leave));
            }
        }
        Screen::Event => {
            if fight(app).can(Go::Run(RunGo::EventChoice(0))) {
                go(app, pad, Go::Run(RunGo::EventChoice((seed % 2) as usize)));
                if fight(app).session.screen == Screen::Event {
                    all_reached(app, "event, after the choice");
                    take_card(app, pad);
                }
            }
            if fight(app).can(Go::Run(RunGo::Leave)) {
                go(app, pad, Go::Run(RunGo::Leave));
            }
        }
        other => panic!("{other:?} in a run"),
    }
}

/// Picks the first card offered and takes it, if cards are asked for.
fn take_card(app: &mut App, pad: Entity) {
    let all = 0..fight(app).session.content.cards.cards.len();
    let offered = all
        .into_iter()
        .find(|&c| fight(app).can(Go::Run(RunGo::PickCard(c))));
    if let Some(c) = offered {
        go(app, pad, Go::Run(RunGo::PickCard(c)));
        go(app, pad, Go::Run(RunGo::TakeCard));
    }
}

#[test]
fn a_controller_takes_every_stop_of_runs() {
    let mut seen = Vec::new();
    for seed in 20..36 {
        let mut f = Fight::open(test_content().clone(), true).instant();
        f.session.setup.seed = seed.to_string();
        f.session.start_run();
        // Enough life to reach the stops further on.
        if let Some(r) = f.session.flow.run_mut() {
            r.start_life = 200_000;
        }
        let (mut app, pad) = laid_out(f);
        press(&mut app, pad, GamepadButton::DPadDown);
        walk_run(&mut app, 80, |app, _, screen| {
            if screen == Screen::RunOver {
                return ControlFlow::Break(());
            }
            if !seen.contains(&screen) {
                all_reached(app, &format!("run {seed}, {screen:?}"));
                seen.push(screen);
            }
            stop(app, pad, seed);
            ControlFlow::Continue(())
        });
        let state = fight(&mut app).session.flow.run().map(|r| r.state.clone());
        if matches!(state, Some(RunState::Won | RunState::Lost)) {
            go(&mut app, pad, Go::Nav(NavGo::Menu));
        }
    }
    for s in [
        Screen::Map,
        Screen::Fight,
        Screen::Reward,
        Screen::Chest,
        Screen::Rest,
        Screen::Event,
    ] {
        assert!(seen.contains(&s), "{s:?} never seen");
    }
}
