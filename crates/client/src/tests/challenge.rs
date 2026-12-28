//! A run raced against Mirror Bot: the switch, the records, the comparison, on a wide screen and a phone.

use super::kit::{drawn, screen};
use super::{app, fight, test_content};
use crate::layout::Layout;
use crate::screens::PickTag;
use crate::state::Fight;
use crate::target::{
    ChallengeGo, Go, Key, NavGo, OptionGo, OptionPick, OverGo, Route, RunGo, SetupGo, Target, Watch,
};
use crate::tests::kit::go;
use bevy::prelude::*;
use duel_core::Limits;
use duel_core::game::Outcome;
use duel_core::run::{NodeKind, NodeRef};
use presenter::Screen;

pub fn small() -> Limits {
    Limits {
        worlds: 2,
        beam: 2,
        nodes: 20,
    }
}

/// Frames until Mirror Bot is done: each one waits for the bot's thread, with no timer and no frame count.
pub(super) fn wait(app: &mut App) {
    while fight(app).session.mirror_busy() {
        let _ = fight(app).session.mirror_wait();
        app.update();
    }
    app.update();
}

/// The first node of the map, its fight lost at once.
fn lose(app: &mut App) {
    for _ in 0..4 {
        let at = screen(app);
        match at {
            Screen::Map => {
                let node = {
                    let f = fight(app);
                    let run = f.session.flow.run().unwrap();
                    let fights = |n: &NodeRef| run.map.node(*n).unwrap().kind == NodeKind::Fight;
                    run.choices().into_iter().find(fights).expect("a fight")
                };
                go(app, Go::Run(RunGo::Node(node)));
            }
            Screen::Fight => break,
            other => panic!("{other:?}"),
        }
    }
    {
        let mut f = fight(app);
        f.session
            .bout
            .game_mut()
            .unwrap()
            .set_outcome(Some(Outcome::Lost));
        f.session.continue_run();
        f.touched();
    }
    app.update();
}

/// A new run, Mirror Bot shown, to its map.
fn start_recorded(app: &mut App) {
    fight(app).session.set_show_mirror(true);
    go(app, Go::Nav(NavGo::NewRun));
    // Seed 4: the watched bot wins its first fight and picks a card (the map length and card changes move it).
    fight(app).session.setup.seed = "4".to_owned();
    go(app, Go::Setup(SetupGo::StartRun));
    assert_eq!(screen(app), Screen::Map);
}

/// The run lost at once, then the comparison of its record.
fn lose_and_compare(app: &mut App) {
    lose(app);
    assert_eq!(screen(app), Screen::RunOver);
    wait(app);
    go(app, Go::Nav(NavGo::Menu));
    go(app, Go::Challenge(ChallengeGo::Records));
    go(app, Go::Challenge(ChallengeGo::Record(0)));
    assert_eq!(screen(app), Screen::ChallengeOver);
}

fn whole_race(layout: Layout) {
    let mut f = Fight::open(test_content().clone(), true).instant();
    f.set_layout(layout);
    let mut app = app(f);
    go(&mut app, Go::Nav(NavGo::Options));
    assert!(
        fight(&mut app).chosen(Go::Set(OptionGo::ShowMirror(false))),
        "hidden at first"
    );
    go(&mut app, Go::Over(OverGo::OptionsPick(OptionPick::Mirror)));
    assert!(drawn(&mut app, Go::Set(OptionGo::ShowMirror(true))));
    go(&mut app, Go::Set(OptionGo::ShowMirror(true)));
    assert!(fight(&mut app).session.shows_mirror());
    go(&mut app, Go::Nav(NavGo::Back));

    start_recorded(&mut app);
    // Left on the map: continued as any run.
    go(&mut app, Go::Nav(NavGo::Menu));
    go(&mut app, Go::Run(RunGo::ContinueRun));
    assert!(fight(&mut app).session.flow.in_challenge());
    lose_and_compare(&mut app);
    route(&mut app);
    go(&mut app, Go::Nav(NavGo::Back));
    assert_eq!(screen(&mut app), Screen::ChallengeRecords);

    go(&mut app, Go::Challenge(ChallengeGo::AskResetRecords));
    fight(&mut app).key(Key::Cancel);
    app.update();
    assert_eq!(screen(&mut app), Screen::ChallengeRecords);
    go(&mut app, Go::Challenge(ChallengeGo::AskResetRecords));
    go(&mut app, Go::Challenge(ChallengeGo::ResetRecords));
    assert!(
        fight(&mut app)
            .session
            .keeper
            .save
            .challenge
            .records
            .is_empty()
    );
    assert!(
        !fight(&mut app).can(Go::Challenge(ChallengeGo::AskResetRecords)),
        "nothing left"
    );
    go(&mut app, Go::Nav(NavGo::Back));
    assert_eq!(screen(&mut app), Screen::Menu);
}

/// From the comparison to the player's route and the bot's, a stop picked, and back.
fn route(app: &mut App) {
    let (mine, bots) = (Go::Route(Route::Of(false)), Go::Route(Route::Of(true)));
    go(app, mine);
    assert_eq!(screen(app), Screen::Route);
    let first = fight(app).session.mirror.route().unwrap().legs[0].path[0];
    let stop = Go::Route(Route::Stop(first));
    assert!(drawn(app, stop) && drawn(app, bots));
    go(app, stop);
    assert!(fight(app).chosen(stop) && fight(app).chosen(mine));
    let replay = Go::Route(Route::Replay);
    let layout = fight(app).layout;
    super::frame::check_overlay(app, Screen::Route);
    for l in [Layout::Wide, Layout::Compact] {
        fight(app).set_layout(l);
        app.update();
        let shown = crate::tests::kit::buttons(app);
        let main = crate::layout::action_bar::main(l);
        assert!(
            shown.contains(&(Target::Screen(replay), main)),
            "{l:?}: replay"
        );
    }
    fight(app).set_layout(layout);
    app.update();
    go(app, replay);
    assert!(fight(app).session.mirror.practicing());
    assert_eq!(screen(app), Screen::Fight);
    assert!(!fight(app).session.mirror.watching(), "the player plays it");
    {
        let mut f = fight(app);
        f.session
            .bout
            .game_mut()
            .unwrap()
            .set_outcome(Some(Outcome::Won));
        f.touched();
    }
    app.update();
    go(app, Go::Run(RunGo::Continue));
    assert_eq!(screen(app), Screen::Route);

    go(app, bots);
    assert!(fight(app).chosen(bots));
    let first = fight(app).session.mirror.route().unwrap().legs[0].path[0];
    go(app, Go::Route(Route::Stop(first)));
    if fight(app).can(replay) {
        go(app, replay);
        assert!(drawn(app, Go::Watch(Watch::Stop)));
        go(app, Go::Watch(Watch::Stop));
        assert_eq!(screen(app), Screen::Route);
    }
    fight(app).key(Key::Cancel);
    app.update();
    assert_eq!(screen(app), Screen::ChallengeOver);
}

#[test]
fn a_run_is_ticked_played_and_found_in_the_records() {
    whole_race(Layout::default());
}

#[test]
fn a_phone_records_a_run_too() {
    whole_race(Layout::Compact);
}

/// The replay's clock moved on by hand, until `done`.
fn run_until(app: &mut App, done: impl Fn(&Fight) -> bool) {
    for i in 0..100_000 {
        if done(&fight(app)) {
            app.update();
            return;
        }
        fight(app).watch_tick(10.0 * f64::from(i));
        if i % 7 == 0 {
            app.update();
        }
    }
    let f = fight(app);
    panic!(
        "the replay never gets there: {:?} {:?}",
        f.session.screen,
        f.session.flow.run().map(|r| r.state.clone())
    );
}

fn watch(layout: Layout) {
    let mut f = Fight::open(test_content().clone(), true).instant();
    f.set_layout(layout);
    let mut app = app(f);
    start_recorded(&mut app);
    lose_and_compare(&mut app);
    let (start, stop) = (Go::Watch(Watch::Start), Go::Watch(Watch::Stop));
    go(&mut app, start);
    assert_eq!(screen(&mut app), Screen::Map);
    assert!(drawn(&mut app, stop) && drawn(&mut app, Go::Watch(Watch::Pause)));
    for forbidden in [
        Go::Over(OverGo::Abandon),
        Go::Nav(NavGo::Menu),
        Go::Over(OverGo::Report),
    ] {
        assert!(!fight(&mut app).can(forbidden), "{forbidden:?}");
    }

    go(&mut app, Go::Watch(Watch::Pause));
    for i in 0..50 {
        fight(&mut app).watch_tick(10.0 * f64::from(i));
    }
    assert!(fight(&mut app).session.flow.run().unwrap().path.is_empty());
    go(&mut app, Go::Watch(Watch::Pause));

    run_until(&mut app, |f| f.session.screen == Screen::Fight);
    assert!(drawn(&mut app, Go::Watch(Watch::Skip)));
    assert!(!fight(&mut app).answers(Target::EndTurn));
    let turn = |app: &mut App| format!("{:?}", fight(app).game().map(|g| g.log()));
    let before = turn(&mut app);
    fight(&mut app).key(Key::EndTurn);
    fight(&mut app).click(Target::Hand(0));
    assert_eq!(turn(&mut app), before, "the player plays nothing");

    go(&mut app, Go::Watch(Watch::Skip));
    run_until(&mut app, |f| f.session.screen != Screen::Fight);
    run_until(&mut app, |f| !f.session.mirror.watching());
    assert_eq!(screen(&mut app), Screen::ChallengeOver);
    assert!(drawn(&mut app, start) && !drawn(&mut app, stop));

    go(&mut app, start);
    run_until(&mut app, |f| f.session.screen == Screen::Fight);
    go(&mut app, stop);
    assert_eq!(screen(&mut app), Screen::ChallengeOver);
    go(&mut app, Go::Nav(NavGo::Back));
    assert_eq!(screen(&mut app), Screen::ChallengeRecords);
}

#[test]
fn the_bots_reward_is_tagged_and_stays_a_while() {
    let f = Fight::open(test_content().clone(), true).instant();
    let mut app = app(f);
    start_recorded(&mut app);
    lose_and_compare(&mut app);
    go(&mut app, Go::Watch(Watch::Start));
    run_until(&mut app, |f| {
        f.session.screen == Screen::Reward && f.session.mirror.watch_pick_shown()
    });
    let picked = fight(&mut app).session.flow.picked().len();
    let w = app.world_mut();
    let tags = w.query::<&PickTag>().iter(w).count();
    assert_eq!(tags, picked);
    assert!(
        picked > 0,
        "the watched pick shows at least one picked card"
    );
    // The clock starts again from here.
    let pause = Target::Screen(Go::Watch(Watch::Pause));
    fight(&mut app).click(pause);
    fight(&mut app).watch_tick(1e7);
    fight(&mut app).click(pause);
    fight(&mut app).watch_tick(1e7);
    fight(&mut app).watch_tick(1e7 + 2.0);
    assert_eq!(screen(&mut app), Screen::Reward, "still looked at");
    fight(&mut app).watch_tick(1e7 + 3.0);
    assert_ne!(screen(&mut app), Screen::Reward);
}

#[test]
fn mirror_bot_is_watched_from_the_comparison() {
    watch(Layout::default());
}

#[test]
fn a_phone_watches_mirror_bot_too() {
    watch(Layout::Compact);
}

/// The menu's daily run starts a run, and its result screen asks to copy the line.
#[test]
fn the_daily_run_starts_from_the_menu_and_its_line_is_copied() {
    let mut app = app(Fight::open(test_content().clone(), true).instant());
    fight(&mut app).session.set_show_mirror(true);
    go(&mut app, Go::Challenge(ChallengeGo::Daily));
    assert_eq!(screen(&mut app), Screen::Map);
    // Given up, not lost in a fight: the day's map may open on none.
    go(&mut app, Go::Over(OverGo::Abandon));
    go(&mut app, Go::Over(OverGo::AbandonYes));
    wait(&mut app);
    go(&mut app, Go::Challenge(ChallengeGo::Records));
    go(&mut app, Go::Challenge(ChallengeGo::Record(0)));
    assert!(!fight(&mut app).session.pages.wants_copy());
    go(&mut app, Go::Challenge(ChallengeGo::CopyDaily));
    let line = fight(&mut app).session.pages.take_copy().expect("a line");
    assert!(line.contains(crate::VERSION), "{line}");
}
