//! Whole runs through the screens, with what can be touched.

use super::kit::{go, layers, no_english_name, play_campfire, play_event, run, walk_run};
use super::{fight, play};
use crate::input::Clickable;
use crate::target::{Go, Key, NavGo, OverGo, RunGo, Target};
use bevy::prelude::*;
use duel_core::Lang;
use duel_core::run::{RestStep, RunState};
use presenter::Screen;
use presenter::nav::Sheet;
use std::ops::ControlFlow;

#[test]
fn the_campfire_rests_or_removes_a_card() {
    for rest in [true, false] {
        let mut app = run(20);
        let mut f = fight(&mut app);
        let open = f.session.flow.run_mut().expect("a run");
        open.state = RunState::Rest(RestStep::Choose);
        f.session.screen = Screen::Rest;
        f.touched();
        app.update();
        play_campfire(&mut app, rest);
    }
}

/// The reward screen opens the run's deck over the offer, every card of it, and closes it.
fn deck_panel(app: &mut App) {
    go(app, Go::Over(OverGo::Deck));
    let deck = fight(app).session.run_deck();
    let run = fight(app).session.flow.run().cloned().expect("a run");
    let total: usize = deck.iter().map(|(_, n)| n).sum();
    assert_eq!(total, run.deck(&fight(app).session.content).len());
    let w = app.world_mut();
    let shown = w
        .query::<&Clickable>()
        .iter(w)
        .filter(|c| matches!(c.0, Target::Screen(Go::Over(OverGo::Look(_)))))
        .count();
    assert_eq!(shown, deck.len());
    for t in [Go::Run(RunGo::Reward(0)), Go::Run(RunGo::Take)] {
        assert!(!fight(app).can(t), "{t:?} under the deck");
    }
    fight(app).key(Key::Cancel);
    app.update();
    assert!(!fight(app).session.nav.has(Sheet::Deck) && fight(app).can(Go::Run(RunGo::Take)));
}

/// What a run did so far.
#[derive(Default)]
struct Tally {
    fights: usize,
    taken: usize,
    rests: usize,
    upgraded: usize,
}

/// A new run of `seed`, set up to reach every screen.
fn start(seed: u64) -> App {
    let mut app = run(seed);
    // Cadenza from the start, as before it was only unlocked (2026-11-28): without it the bot never reaches the rest.
    if let Some(r) = fight(&mut app).session.flow.run_mut() {
        r.powers.push("cadenza".into());
        r.equipped.push("cadenza".into());
    }
    // Each language in turn.
    for _ in 0..seed as usize % Lang::ALL.len() {
        fight(&mut app).session.switch_language();
    }
    fight(&mut app).touched();
    app.update();
    app
}

/// Picks of the offer, the deck looked at over it first.
fn take_reward(app: &mut App, tally: &mut Tally) {
    deck_panel(app);
    // 0, 1 or 2 cards.
    let n = tally.fights % 3;
    for i in 0..n {
        go(app, Go::Run(RunGo::Reward(i)));
    }
    if n == 2 {
        // Full: a third one is refused.
        fight(app).click(Target::Screen(Go::Run(RunGo::Reward(2))));
        assert_eq!(fight(app).session.flow.picked(), [0, 1]);
    }
    if n == 0 {
        fight(app).key(Key::Enter);
        assert_eq!(fight(app).session.screen, Screen::Reward);
    }
    go(app, Go::Run(RunGo::Take));
    tally.taken += n;
    let cards = fight(app).session.flow.run().map(|r| r.cards.len());
    assert_eq!(cards, Some(tally.taken));
}

fn open_chest(app: &mut App, label: &str) {
    let run = fight(app).session.flow.run().cloned().expect("a run");
    assert!(matches!(run.state, RunState::Chest(Some(_))), "{label}");
    go(app, Go::Run(RunGo::TakeRelic));
    assert_eq!(fight(app).session.screen, Screen::Map);
    let owned = fight(app).session.flow.run().map(|r| r.relics.len());
    assert_eq!(owned, Some(run.relics.len() + 1), "{label}");
}

fn take_upgrade(app: &mut App, label: &str) {
    fight(app).key(Key::Enter);
    assert!(!fight(app).can(Go::Run(RunGo::Take)), "nothing picked");
    go(app, Go::Run(RunGo::Upgrade(0)));
    go(app, Go::Run(RunGo::Upgrade(1)));
    assert_eq!(fight(app).session.flow.picked(), [1]);
    let s = &fight(app).session;
    let biome = s.flow.run().map_or(0, |r| r.biome);
    let last = s.content.last_biome(biome);
    go(app, Go::Run(RunGo::Take));
    // Another boss than the last leaves a piece of gear to take or not.
    if fight(app).session.screen == Screen::Gear {
        go(app, Go::Run(RunGo::Found(0)));
        go(app, Go::Run(RunGo::Take));
    }
    // The last boss ends the run; another one opens the next biome's map.
    let s = &fight(app).session;
    let next = if last { Screen::RunOver } else { Screen::Map };
    assert_eq!(s.screen, next, "{label}");
    if !last {
        assert_eq!(s.flow.run().map(|r| r.biome), Some(biome + 1), "{label}");
    }
}

/// Does what the screen asks for; breaks once the run is over.
fn step(app: &mut App, screen: Screen, seed: u64, tally: &mut Tally) -> ControlFlow<()> {
    let label = format!("run {seed}, fight {}", tally.fights);
    match screen {
        Screen::Map => {
            let next = fight(app).session.flow.run().map(|r| r.choices()[0]);
            go(app, Go::Run(RunGo::Node(next.expect("a node"))));
        }
        Screen::Fight => {
            assert!(fight(app).game().is_some_and(|g| g.stepping()));
            play(app, seed.is_multiple_of(2), &label);
            tally.fights += 1;
            // The finished fight goes on by itself to its result.
            app.update();
            assert_ne!(fight(app).session.screen, Screen::Fight, "{label}");
        }
        Screen::Reward => take_reward(app, tally),
        Screen::Chest => open_chest(app, &label),
        Screen::Shop => go(app, Go::Run(RunGo::LeaveShop)),
        Screen::Rest => {
            let run = fight(app).session.flow.run().cloned().expect("a run");
            assert!(matches!(run.state, RunState::Rest(_)), "{label}");
            tally.rests += 1;
            play_campfire(app, seed.is_multiple_of(2));
            tally.taken = fight(app).session.flow.run().map_or(0, |r| r.cards.len());
        }
        Screen::Event => {
            play_event(app, seed);
            let f = fight(app);
            if f.session.screen != Screen::RunOver {
                assert_eq!(f.session.screen, Screen::Map, "{label}");
            }
            tally.taken = f.session.flow.run().map_or(0, |r| r.cards.len());
        }
        Screen::Upgrade => {
            take_upgrade(app, &label);
            tally.upgraded += 1;
        }
        Screen::RunOver => return ControlFlow::Break(()),
        other => panic!("{label}: {other:?} in a run"),
    }
    ControlFlow::Continue(())
}

/// The run is won or lost, and the menu forgets it.
fn check_over(app: &mut App, seed: u64, tally: &Tally) {
    let (state, biome) = fight(app)
        .session
        .flow
        .run()
        .map(|r| (r.state.clone(), r.biome))
        .expect("a run");
    assert!(matches!(state, RunState::Won | RunState::Lost));
    let won = state == RunState::Won;
    assert!(
        !won || tally.rests > 0,
        "run {seed}: a rest site before the boss"
    );
    // One upgrade per boss beaten, unless the deck has no Unique card to upgrade (the screen is skipped).
    assert!(
        tally.upgraded <= biome + usize::from(won),
        "run {seed}: the boss reward"
    );
    go(app, Go::Nav(NavGo::Menu));
    let f = fight(app);
    assert!(f.session.screen == Screen::Menu && f.session.flow.run().is_none());
    assert!(!f.can(Go::Run(RunGo::ContinueRun)), "the run is over");
    no_english_name(app, "menu");
}

#[test]
fn screens_play_whole_runs() {
    let mut seen = Vec::new();
    // Seeds found once: 20 reaches the map, an event, a fight and the end (lost), 21 a reward, 36 a chest and 54 a
    // rest site (the greedy bot rarely gets there since the role rewrite, 2026-11-26). Both parities, both
    // languages.
    for seed in [20, 21, 36, 54] {
        let mut app = start(seed);
        let mut tally = Tally::default();
        walk_run(&mut app, usize::MAX, |app, _, screen| {
            let label = format!("run {seed}, fight {}", tally.fights);
            assert!(fight(app).error().is_none(), "{label}");
            no_english_name(app, &format!("{label}, {screen:?}"));
            assert_eq!(layers(app), usize::from(screen != Screen::Fight));
            if !seen.contains(&screen) {
                super::deck::look(app);
                // The map has its own test, a fight its own HUD.
                if !matches!(screen, Screen::Map | Screen::Fight) {
                    super::frame::check(app, screen);
                }
                seen.push(screen);
            }
            step(app, screen, seed, &mut tally)
        });
        check_over(&mut app, seed, &tally);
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
