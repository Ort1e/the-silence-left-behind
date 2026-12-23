//! A phone in landscape: the compact layout, its on-screen Cancel, Log and digits, and the taps that
//! picking loses.

use super::kit::texts;
use super::pointer::{entity, hit, pointer, ready};
use super::{app, fight, play, start, test_content};
use crate::fight::sync::{Home, Slot};
use crate::input::{Clickable, Hover, touch};
use crate::layout::Layout;
use crate::look::button::Button;
use crate::state::Fight;
use crate::target::{Go, NavGo, OverGo, Pile, RunGo, SetupGo, Target};
use crate::tests::kit::run;
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::picking::events::PointerClick;
use bevy::picking::hover::HoverMap;
use bevy::picking::pointer::{PointerButton, PointerId};
use bevy::prelude::*;
use duel_core::RunState;
use duel_core::run::RestStep;
use presenter::Screen;
use presenter::nav::Sheet;

fn compact(app: &mut App, layout: Layout) {
    fight(app).set_layout(layout);
    app.update();
}

/// How many entities can be clicked for `t`.
fn count(app: &mut App, t: Target) -> usize {
    let w = app.world_mut();
    let mut q = w.query::<&Clickable>();
    q.iter(w).filter(|c| c.0 == t).count()
}

fn enabled(app: &mut App, t: Target) -> bool {
    let e = entity(app, t);
    app.world().get::<Button>(e).expect("a button").on
}

#[test]
fn clicks_and_drags_play_whole_fights_on_a_phone() {
    let c = test_content();
    let enemies: Vec<String> = c.enemies.iter().map(|e| e.id.clone()).collect();
    for (seed, enemy) in enemies.iter().enumerate() {
        let start = start(c, enemy, seed as u64, seed % 2 == 1);
        let mut app = app(Fight::new(c.clone(), start, true).instant());
        compact(&mut app, Layout::Compact);
        play(&mut app, seed % 2 == 0, &format!("phone {enemy} {seed}"));
    }
}

#[test]
fn a_turned_phone_puts_everything_again_once() {
    let mut app = ready();
    let log = Target::Screen(Go::Over(OverGo::Log));
    assert_eq!(
        count(&mut app, log),
        1,
        "the RunBar's Log, no grid on the wide screen"
    );
    assert_eq!(count(&mut app, Target::Cancel), 0);
    for layout in [Layout::Compact, Layout::Wide, Layout::Compact] {
        compact(&mut app, layout);
        app.update();
        for t in [
            Target::EndTurn,
            Target::Next,
            Target::Skip,
            Target::Speed,
            Target::Answers,
            Target::Power,
            Target::Screen(Go::Over(OverGo::RunMenu)),
            Target::Pile(Pile::Deck),
        ] {
            assert_eq!(count(&mut app, t), 1, "{layout:?} {t:?}");
        }
        let buttons = usize::from(layout.compact());
        assert_eq!(count(&mut app, Target::Cancel), buttons, "{layout:?}");
        // The wide screen's is in the RunBar, the phone's in the grid.
        assert_eq!(count(&mut app, log), 1, "{layout:?}");
        // The hand's cards are where the layout says.
        let n = fight(&mut app).playback.stage().player.hand.len();
        let w = app.world_mut();
        let mut q = w.query::<(&Slot, &Home)>();
        let mut hand = 0;
        for (slot, home) in q.iter(w) {
            if let Target::Hand(i) = slot.target {
                assert_eq!(home.rect, layout.hand(i, n).0, "{layout:?}");
                hand += 1;
            }
        }
        assert_eq!(hand, n);
    }
}

#[test]
fn the_cancel_button_lets_go_of_the_held_card() {
    let mut app = ready();
    compact(&mut app, Layout::Compact);
    assert!(!enabled(&mut app, Target::Cancel), "nothing to cancel");
    let n = fight(&mut app).playback.stage().player.hand.len();
    let card = (0..n)
        .map(Target::Hand)
        .find(|&t| fight(&mut app).glows(t))
        .expect("a playable card");
    fight(&mut app).click(card);
    app.update();
    assert!(enabled(&mut app, Target::Cancel));
    fight(&mut app).click(Target::Cancel);
    app.update();
    assert_eq!(fight(&mut app).picking.held(), None);
    assert!(!enabled(&mut app, Target::Cancel));
}

#[test]
fn a_phone_drops_the_keys_from_the_labels() {
    let mut app = ready();
    let wide = fight(&mut app).keyless("End turn (E)".into());
    assert_eq!(wide, "End turn (E)");
    compact(&mut app, Layout::Compact);
    for (label, short) in [
        ("End turn (E)", "End turn"),
        ("Back (Esc)", "Back"),
        ("Help (?)", "Help"),
        ("Take 1 card", "Take 1 card"),
    ] {
        assert_eq!(fight(&mut app).keyless(label.into()), short);
    }
}

#[test]
fn the_seed_is_typed_on_screen() {
    let mut app = run(3);
    {
        let mut f = fight(&mut app);
        f.click(Target::Screen(Go::Nav(NavGo::Menu)));
        f.click(Target::Screen(Go::Nav(NavGo::NewRun)));
        assert_eq!(f.session.screen, Screen::NewRun);
    }
    app.update();
    let zero = Target::Screen(Go::Setup(SetupGo::SeedDigit(0)));
    assert_eq!(count(&mut app, zero), 0, "a keyboard types it");
    // A finger on a wide screen (a tablet) gets the digits too, as a phone does.
    fight(&mut app).finger_touched();
    fight(&mut app).touched();
    app.update();
    assert_eq!(count(&mut app, zero), 1);
    compact(&mut app, Layout::Compact);
    for d in 0..10 {
        assert_eq!(
            count(&mut app, Target::Screen(Go::Setup(SetupGo::SeedDigit(d)))),
            1
        );
    }
    let mut f = fight(&mut app);
    for _ in 0..25 {
        f.click(Target::Screen(Go::Setup(SetupGo::SeedErase)));
    }
    assert_eq!(f.session.setup.seed, "");
    assert!(!f.can(Go::Setup(SetupGo::StartRun)), "no seed yet");
    for d in [4, 2] {
        f.click(Target::Screen(Go::Setup(SetupGo::SeedDigit(d))));
    }
    assert_eq!(f.session.setup.seed, "42");
    f.click(Target::Screen(Go::Setup(SetupGo::SeedErase)));
    assert_eq!(f.session.setup.seed, "4");
    for _ in 0..25 {
        f.click(Target::Screen(Go::Setup(SetupGo::SeedDigit(1))));
    }
    assert_eq!(f.session.setup.seed.len(), 20);
}

fn finger(app: &mut App, phase: TouchPhase, id: u64, position: Vec2) {
    app.world_mut().write_message(TouchInput {
        phase,
        position,
        window: Entity::PLACEHOLDER,
        force: None,
        id,
    });
}

/// What picking would say is under finger `id`: the entity of `t`.
fn under(app: &mut App, id: u64, t: Target) {
    let e = entity(app, t);
    let mut map = HoverMap::default();
    map.0
        .entry(PointerId::Touch(id))
        .or_default()
        .insert(e, hit());
    app.insert_resource(map);
}

/// A tap that starts and ends in one frame. `moved`: how far the finger went.
fn tap(app: &mut App, id: u64, moved: f32) {
    finger(app, TouchPhase::Started, id, Vec2::ZERO);
    finger(app, TouchPhase::Ended, id, Vec2::new(moved, 0.0));
    app.update();
}

#[test]
fn a_tap_within_one_frame_is_not_lost() {
    let mut app = ready();
    under(&mut app, 1, Target::EndTurn);
    tap(&mut app, 1, 40.0);
    assert!(!fight(&mut app).session.bout.busy(), "a swipe is no tap");
    under(&mut app, 2, Target::EndTurn);
    tap(&mut app, 2, 3.0);
    assert!(fight(&mut app).session.bout.busy(), "the turn ended");
}

#[test]
fn a_tap_that_picking_clicked_is_not_clicked_twice() {
    let mut app = ready();
    under(&mut app, 1, Target::Screen(Go::Over(OverGo::RunMenu)));
    let entity = entity(&mut app, Target::Screen(Go::Over(OverGo::RunMenu)));
    app.world_mut().write_message(PointerClick {
        entity,
        pointer: pointer(PointerId::Touch(1)),
        button: PointerButton::Primary,
        hit: hit(),
        duration: default(),
        count: 1,
    });
    tap(&mut app, 1, 0.0);
    assert!(
        !fight(&mut app).nav.has(Sheet::RunMenu),
        "only picking's click counts"
    );
    under(&mut app, 2, Target::Screen(Go::Over(OverGo::RunMenu)));
    tap(&mut app, 2, 0.0);
    assert!(fight(&mut app).nav.has(Sheet::RunMenu));
}

#[test]
fn a_tap_over_two_frames_is_picking_s_alone() {
    let mut app = ready();
    under(&mut app, 1, Target::EndTurn);
    finger(&mut app, TouchPhase::Started, 1, Vec2::ZERO);
    app.update();
    finger(&mut app, TouchPhase::Ended, 1, Vec2::ZERO);
    app.update();
    assert!(!fight(&mut app).session.bout.busy());
}

/// A phone's run at its reward or at its boss's upgrade, without playing to it.
fn offer(screen: Screen) -> App {
    let mut app = run(20);
    let mut f = fight(&mut app);
    let card = f.session.content.cards.id("brass_lament");
    let upgrades = f.session.flow.run().map(|r| r.upgrades(&f.session.content));
    let run = f.session.flow.run_mut().expect("a run");
    run.state = match screen {
        Screen::Upgrade => RunState::Upgrade(upgrades.expect("a run")),
        _ => RunState::Reward(vec![card]),
    };
    f.session.screen = screen;
    f.touched();
    compact(&mut app, Layout::Compact);
    app
}

/// A click of finger `id` on the entity of `t`, held for `held`.
fn click_of(app: &mut App, id: u64, t: Target, held: std::time::Duration) {
    let entity = entity(app, t);
    app.world_mut().trigger(PointerClick {
        entity,
        pointer: pointer(PointerId::Touch(id)),
        button: PointerButton::Primary,
        hit: hit(),
        duration: held,
        count: 1,
    });
    app.update();
}

#[test]
fn a_phone_reads_an_offered_card_by_holding_it() {
    for (screen, go) in [
        (Screen::Reward, Go::Run(RunGo::Reward(0))),
        (Screen::Upgrade, Go::Run(RunGo::Upgrade(0))),
    ] {
        let mut app = offer(screen);
        let t = Target::Screen(go);
        app.world_mut().resource_mut::<Hover>().0 = Some(t);
        app.update();
        let f = fight(&mut app);
        let id = match screen {
            Screen::Upgrade => presenter::view::UpgradeView::of(&f.session).map(|v| v.offer[0].id),
            _ => presenter::view::RewardView::of(&f.session).map(|v| v.offer[0].id),
        };
        let about = presenter::view::CardAbout::of(&f.session, id.expect("an offer"));
        let (line, body) = (about.line, about.text);
        let shown = texts(&mut app);
        assert!(shown.contains(&line), "{screen:?}: {line} in {shown:?}");
        assert!(shown.contains(&body), "{screen:?}: {body} in {shown:?}");
        click_of(&mut app, 1, t, touch::HOLD);
        assert!(
            !fight(&mut app).chosen(go),
            "{screen:?}: a long press reads"
        );
        click_of(&mut app, 2, t, default());
        assert!(fight(&mut app).chosen(go), "{screen:?}: a tap picks");
    }
}

#[test]
fn a_swipe_over_the_deck_grid_picks_nothing() {
    let mut app = run(3);
    let mut f = fight(&mut app);
    let run = f.session.flow.run_mut().expect("a run");
    run.state = RunState::Rest(RestStep::Choose);
    f.session.screen = Screen::Rest;
    f.click(Target::Screen(Go::Run(RunGo::Prepare)));
    compact(&mut app, Layout::Compact);
    let go = {
        let w = app.world_mut();
        let mut q = w.query::<&Clickable>();
        q.iter(w)
            .find_map(|c| match c.0 {
                Target::Screen(go @ Go::Run(RunGo::PickCard(_))) => Some(go),
                _ => None,
            })
            .expect("a card to give up")
    };
    let card = Target::Screen(go);
    let up = Vec2::new(0.0, -80.0);
    finger(&mut app, TouchPhase::Started, 1, Vec2::ZERO);
    app.update();
    finger(&mut app, TouchPhase::Moved, 1, up);
    app.update();
    finger(&mut app, TouchPhase::Ended, 1, up);
    click_of(&mut app, 1, card, default());
    assert!(!fight(&mut app).chosen(go), "a swipe scrolls");
    finger(&mut app, TouchPhase::Started, 2, Vec2::ZERO);
    app.update();
    click_of(&mut app, 2, card, default());
    assert!(fight(&mut app).chosen(go), "a tap picks");
}
