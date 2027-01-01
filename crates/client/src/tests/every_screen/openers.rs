//! Every screen, overlay and fight state, and how to open it from the start menu (fixed seeds).

use super::elite;
use super::gear::{
    binder_page, boss_gear, branches_read, geared_shop, levels, new_on, new_relics, piece_picked,
    selling, tree_picked, walk,
};
use super::{fight, settle};
use crate::target::{ChallengeGo, Go, NavGo, OverGo, Pile, Route, RunGo, SetupGo, Target};
use bevy::prelude::*;
use duel_core::game::Outcome;
use duel_core::run::{EventState, EventStep, NodeKind, RestStep, RunState, Shelf, ShopStock};
use presenter::{Screen, Session};

/// The seed of every run here.
const SEED: &str = "42";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Group {
    Menu,
    Run,
    Overlay,
    Fight,
}

pub(super) struct Case {
    pub name: &'static str,
    pub group: Group,
    /// From the start menu to where it opens from.
    pub before: fn(&mut App),
    /// Opens it; again after Esc, for the leak check.
    pub open: fn(&mut App),
    /// What is open then (`super::state`).
    pub shows: &'static str,
    /// What Esc leads to.
    pub esc: &'static str,
}

const fn case(
    name: &'static str,
    group: Group,
    before: fn(&mut App),
    open: fn(&mut App),
    (shows, esc): (&'static str, &'static str),
) -> Case {
    Case {
        name,
        group,
        before,
        open,
        shows,
        esc,
    }
}

use Group::{Fight as F, Menu as M, Overlay as O, Run as R};

/// One line per case: name, group, before, open, (what shows, where Esc leads).
#[rustfmt::skip]
pub(super) const CASES: &[Case] = &[
    // The start menu and the screens it opens.
    case("menu", M, none, none, ("Menu", "Menu")),
    case("analytics consent", M, none, |a| {
        with(a, |s| s.set_analytics(presenter::save::AnalyticsConsent::Unasked));
    }, ("Menu", "Menu")),
    case("new run", M, none, |a| tap(a, Go::Nav(NavGo::NewRun)), ("NewRun", "Menu")),
    case("new run, levels", M, none, levels, ("NewRun", "Menu")),
    case("tutorial offer", M, none, unseen_tutorial, ("TutorialOffer", "NewRun")),
    case("new run, seed refused", M, |a| tap(a, Go::Nav(NavGo::NewRun)), refused, ("NewRun", "Menu")),
    // Dev builds only.
    case("single fight", M, none, setup, ("Setup", "Menu")),
    case("options", M, none, |a| tap(a, Go::Nav(NavGo::Options)), ("Menu+options", "Menu")),
    case("help", M, |a| tap(a, Go::Nav(NavGo::Options)), |a| tap(a, Go::Nav(NavGo::Controls)), ("Menu+options+help", "Menu+options")),
    case("guide", M, none, |a| tap(a, Go::Nav(NavGo::Guide)), ("Menu+guide", "Menu")),
    case("guide, contents", M, none, |a| walk(a, &[NavGo::Guide, NavGo::GuideContents]), ("Menu+guide", "Menu")),
    case("guide, section", M, none, |a| walk(a, &[NavGo::Guide, NavGo::GuideContents, NavGo::GuideSection(5)]), ("Menu+guide", "Menu")),
    case("notes", M, none, |a| tap(a, Go::Nav(NavGo::Notes)), ("Notes", "Menu")),
    case("credits", M, none, |a| tap(a, Go::Nav(NavGo::Credits)), ("Credits", "Menu")),
    case("collection", M, none, |a| tap(a, Go::Nav(NavGo::Collection)), ("Collection", "Menu")),
    case("collection, contents", M, none, |a| walk(a, &[NavGo::Collection, NavGo::CollectionContents]), ("Collection", "Menu")),
    case("powers", M, none, |a| tap(a, Go::Nav(NavGo::Powers)), ("Powers", "Menu")),
    case("powers, contents", M, none, |a| walk(a, &[NavGo::Powers, NavGo::PowersContents]), ("Powers", "Menu")),
    case("powers, page", M, none, |a| walk(a, &[NavGo::Powers, NavGo::PowersContents, NavGo::PowersPage(0)]), ("Powers", "Menu")),
    case("gear found", M, none, binder_page, ("Binder", "Menu")),
    case("gear found, none", M, none, |a| tap(a, Go::Nav(NavGo::Binder)), ("Binder", "Menu")),
    case("gear found, contents", M, none, |a| walk(a, &[NavGo::Binder, NavGo::BinderContents]), ("Binder", "Menu")),
    case("start menu, new", M, none, |a| new_on(a, &[]), ("Menu", "Menu")),
    case("gear found, new", M, none, |a| new_on(a, &[NavGo::Binder]), ("Binder", "Menu")),
    case("collection, new", M, none, |a| new_on(a, &[NavGo::Collection]), ("Collection", "Menu")),
    case("powers, new relics", M, none, new_relics, ("Powers", "Menu")),
    case("records", M, recorded, |a| tap(a, Go::Challenge(ChallengeGo::Records)), ("ChallengeRecords", "Menu")),
    case("record", M, records, |a| tap(a, Go::Challenge(ChallengeGo::Record(0))), ("ChallengeOver", "ChallengeRecords")),
    case("route", M, record, route, ("Route", "ChallengeOver")),
    case("reset records", M, records, |a| tap(a, Go::Challenge(ChallengeGo::AskResetRecords)), ("ResetChallenge", "ChallengeRecords")),
    case("options, reset", M, left, |a| tap(a, Go::Nav(NavGo::Options)), ("Menu+options", "Menu")),
    case("reset progress", M, |a| { left(a); tap(a, Go::Nav(NavGo::Options)); }, |a| tap(a, Go::Nav(NavGo::AskReset)), ("ResetProgress", "Menu")),
    case("error", M, none, broken, ("Fight", "Fight")),
    // The stops of a run.
    case("map", R, none, map, ("Map", "Map+tools")),
    case("inventory", R, map, |a| tap(a, Go::Run(RunGo::Inventory)), ("Inventory", "Map")),
    case("map, point to place", R, none, map_point, ("Map", "Map+tools")),
    case("map, elite pointed at", R, map, elite::pointed_at, ("Map", "Map+tools")),
    case("traveler", R, map_point, |a| tap(a, Go::Run(RunGo::Traveler)), ("Traveler", "Map")),
    case("traveler, point picked", R, map, point_picked, ("Traveler", "Map")),
    case("traveler, power tree", R, map, tree_picked, ("Traveler", "Traveler")),
    case("traveler, piece picked", R, map, piece_picked, ("Traveler", "Map")),
    case("traveler, rare picked", R, map, elite::rare_picked, ("Traveler", "Map")),
    case("event", R, map, |a| event(a, EventStep::Choose), ("Event", "Event+tools")),
    case("event, card removed", R, map, |a| event(a, EventStep::Remove), ("Event", "Event")),
    case("event, card given", R, map, staple, ("Event", "Event+tools")),
    case("event, card to swap", R, map, |a| event(a, EventStep::Swap), ("Event", "Event")),
    case("event, swap offer", R, map, event_swap_offer, ("Event", "Event")),
    case("event, rare card", R, map, rare, ("Event", "Event+tools")),
    case("rest", R, map, rest, ("Rest", "Rest+tools")),
    case("rest, card to swap", R, map_rest, |a| tap(a, Go::Run(RunGo::Prepare)), ("Rest", "Rest")),
    case("rest, swap offer", R, map_rest, swap_offer, ("Rest", "Rest")),
    case("chest", R, map, chest, ("Chest", "Chest+tools")),
    case("shop", R, map, shop, ("Shop", "Shop+tools")),
    case("shop, card removal", R, map, removal, ("Shop", "Shop")),
    case("shop, selling", R, map, selling, ("Shop", "Shop")),
    case("reward", R, to_fight, win, ("Reward", "Reward+tools")),
    case("upgrade", R, to_fight, upgrade, ("Upgrade", "Upgrade+tools")),
    case("reward, elite piece", R, map, elite::beaten, ("Reward", "Reward+tools")),
    case("boss gear", R, to_fight, boss_gear, ("Gear", "Gear+tools")),
    case("run over", R, to_fight, lose, ("RunOver", "RunOver+tools")),
    // What opens over a stop. Clicked even where no button shows it: Esc then closes it
    // rather than going back to the run menu.
    case("deck", O, map, |a| click(a, Target::Screen(Go::Over(OverGo::Deck))), ("Map+deck", "Map")),
    case("journal", O, map, |a| tap(a, Go::Over(OverGo::Log)), ("Map+log", "Map")),
    case("relics", O, map, |a| click(a, Target::Screen(Go::Over(OverGo::Relics))), ("Map+relics", "Map")),
    case("traveler, read", O, geared_shop, |a| tap(a, Go::Over(OverGo::Traveler)), ("Shop+traveler", "Shop")),
    case("traveler, branches read", O, geared_shop, branches_read, ("Shop+traveler", "Shop+traveler")),
    // From the run menu: Esc goes back to it.
    case("report", O, map, |a| tap(a, Go::Over(OverGo::Report)), ("Map+report", "Map+tools")),
    case("run menu", O, map, |a| tap(a, Go::Over(OverGo::RunMenu)), ("Map+tools", "Map")),
    case("abandon", O, map_tools, |a| tap(a, Go::Over(OverGo::Abandon)), ("Map+confirm", "Map+tools")),
    case("reward's deck", O, reward, |a| click(a, Target::Screen(Go::Over(OverGo::Deck))), ("Reward+deck", "Reward")),
    case("run menu over a fight", O, to_fight, |a| tap(a, Go::Over(OverGo::RunMenu)), ("Fight+tools", "Fight")),
    // A fight: its HUD, the prompt of a held card, a pile, its end.
    case("fight", F, map, fight_node, ("Fight", "Fight+tools")),
    case("fight, elite", F, map, elite::fought, ("Fight", "Fight+tools")),
    case("fight, card held", F, to_fight, held, ("Fight", "Fight")),
    case("fight, pile", F, to_fight, |a| click(a, Target::Pile(Pile::Deck)), ("Fight", "Fight")),
    case("board", F, to_fight, board, ("Reward+board", "Reward")),
];

fn none(_: &mut App) {}

/// The player has not seen the tutorial yet: "New run" offers it. Esc declines it, so the flag is set again.
fn unseen_tutorial(app: &mut App) {
    with(app, |s| s.keeper.save.progress.tutorial_done = false);
    tap(app, Go::Nav(NavGo::NewRun));
}

/// Clicks a screen button that must be drawn and do something.
pub(super) fn tap(app: &mut App, go: Go) {
    crate::tests::kit::go(app, go);
    settle(app);
}

fn click(app: &mut App, t: Target) {
    fight(app).click(t);
    settle(app);
}

/// Changes the session as a click would, then draws.
pub(super) fn with(app: &mut App, change: impl FnOnce(&mut Session)) {
    change(&mut fight(app).session);
    settle(app);
}

fn refused(app: &mut App) {
    with(app, |s| {
        s.setup.seed = "x".into();
        s.start_run();
    });
}

fn setup(app: &mut App) {
    with(app, |s| s.open_setup());
}

/// A run on its map.
pub(super) fn map(app: &mut App) {
    tap(app, Go::Nav(NavGo::NewRun));
    with(app, |s| s.setup.seed = SEED.into());
    tap(app, Go::Setup(SetupGo::StartRun));
}

/// A run on its map with a point waiting.
fn map_point(app: &mut App) {
    map(app);
    with(app, |s| s.flow.run_mut().expect("a run").stats.points = 1);
}

/// The traveler's page with every step reached and a stat picked: the most it says.
fn point_picked(app: &mut App) {
    with(app, |s| {
        let run = s.flow.run_mut().expect("a run");
        (run.stats.vigor, run.stats.focus, run.stats.memory) = (6, 3, 6);
        run.stats.points = 12;
    });
    tap(app, Go::Over(OverGo::Traveler));
    tap(app, Go::Run(RunGo::Stat(2)));
}

/// A run given up after its first node: a record.
fn recorded(app: &mut App) {
    map(app);
    let node = fight(app).session.flow.run().expect("a run").choices()[0];
    with(app, |s| {
        s.pick_node(node);
        s.abandon();
    });
    // Mirror Bot's run done: the record no longer changes under the checks.
    super::super::challenge::wait(app);
    settle(app);
}

fn records(app: &mut App) {
    recorded(app);
    tap(app, Go::Challenge(ChallengeGo::Records));
}

fn record(app: &mut App) {
    records(app);
    tap(app, Go::Challenge(ChallengeGo::Record(0)));
}

fn route(app: &mut App) {
    tap(app, Go::Route(Route::Of(false)));
    let first = fight(app).session.mirror.route().map(|r| r.legs[0].path[0]);
    tap(app, Go::Route(Route::Stop(first.expect("a route"))));
}

/// A run left on its map: something to reset.
fn left(app: &mut App) {
    map(app);
    tap(app, Go::Nav(NavGo::Menu));
}

/// No fight and no screen: the error that kept it from starting.
fn broken(app: &mut App) {
    with(app, |s| {
        s.error = Some(s.say(presenter::text::Notice::SeedNumber));
        s.bout.drop_game();
        s.screen = Screen::Fight;
    });
}

fn event(app: &mut App, step: EventStep) {
    with(app, |s| {
        let event = s.content.events[0].id.clone();
        let run = s.flow.run_mut().expect("a run");
        run.state = RunState::Event(EventState::at_step(&event, step));
        s.screen = Screen::Event;
    });
}

/// An event that gives a card among those a won fight offers.
fn staple(app: &mut App) {
    let offer = offer(app);
    event(app, EventStep::Staple(offer));
}

/// An event that gives a Rare card: here, among those a won fight offers.
fn rare(app: &mut App) {
    let offer = offer(app);
    event(app, EventStep::Rare(offer));
}

/// An event's swap: a card of the deck picked, the cards offered in its place.
fn event_swap_offer(app: &mut App) {
    event(app, EventStep::Swap);
    pick_first(app);
}

/// The cards a won fight offers, the run back on its map.
fn offer(app: &mut App) -> Vec<duel_core::CardId> {
    let mut f = fight(app);
    let run = f.session.flow.run_mut().expect("a run");
    let saved = run.clone();
    let node = run.choices().into_iter().find(|&n| {
        let kind = run.map.node(n).map(|n| n.kind);
        kind == Some(NodeKind::Fight)
    });
    f.session.pick_node(node.expect("a fight"));
    f.session.win_fight(20);
    let offer = match f.session.flow.run().map(|r| &r.state) {
        Some(RunState::Reward(offer)) => offer.clone(),
        other => panic!("no reward: {other:?}"),
    };
    f.session.flow.set_run(Some(saved));
    f.session.screen = Screen::Map;
    offer
}

fn map_rest(app: &mut App) {
    map(app);
    rest(app);
}

fn rest(app: &mut App) {
    with(app, |s| {
        s.flow.run_mut().expect("a run").state = RunState::Rest(RestStep::Choose);
        s.screen = Screen::Rest;
    });
}

/// Picks the first card that can be swapped: the cards offered in its place.
fn swap_offer(app: &mut App) {
    tap(app, Go::Run(RunGo::Prepare));
    pick_first(app);
}

/// Picks the first card that can be picked, and takes it.
fn pick_first(app: &mut App) {
    let all = 0..fight(app).session.content.cards.cards.len();
    let card = all
        .into_iter()
        .find(|&c| fight(app).can(Go::Run(RunGo::PickCard(c))));
    tap(app, Go::Run(RunGo::PickCard(card.expect("a card to swap"))));
    tap(app, Go::Run(RunGo::TakeCard));
}

fn chest(app: &mut App) {
    with(app, |s| {
        let relic = s.content.relics[0].id.clone();
        s.flow.run_mut().expect("a run").state = RunState::Chest(Some(relic));
        s.screen = Screen::Chest;
    });
}

/// The Reminder with full shelves and the shards to buy from them.
pub(super) fn shop(app: &mut App) {
    with(app, |s| {
        let cards: Vec<_> = (0..5)
            .map(|card| Shelf {
                card,
                price: 40,
                neutral: card > 2,
            })
            .collect();
        let relic = Some((s.content.relics[0].id.clone(), 140));
        let run = s.flow.run_mut().expect("a run");
        run.shards = 100;
        let gear = Some(("storm_lamp".to_owned(), 80));
        run.state = RunState::Shop(ShopStock { cards, relic, gear });
        s.screen = Screen::Shop;
    });
}

fn removal(app: &mut App) {
    shop(app);
    tap(app, Go::Run(RunGo::RemoveForShards));
}

/// A run, in its first fight.
fn to_fight(app: &mut App) {
    map(app);
    fight_node(app);
}

/// The first fight node of the map, stepped to the player's turn.
fn fight_node(app: &mut App) {
    let node = {
        let f = fight(app);
        let run = f.session.flow.run().expect("a run");
        let kind = |n| run.map.node(n).map(|n| n.kind);
        run.choices()
            .into_iter()
            .find(|&n| kind(n) == Some(NodeKind::Fight))
    };
    tap(
        app,
        Go::Run(RunGo::Node(node.expect("a fight on the first floor"))),
    );
    for _ in 0..50 {
        if !fight(app).session.bout.busy() {
            break;
        }
        click(app, Target::Next);
    }
}

/// The run menu over the map.
fn map_tools(app: &mut App) {
    map(app);
    tap(app, Go::Over(OverGo::RunMenu));
}

/// The reward of the first fight.
pub(super) fn reward(app: &mut App) {
    to_fight(app);
    win(app);
}

pub(super) fn win(app: &mut App) {
    with(app, |s| s.win_fight(20));
}

fn upgrade(app: &mut App) {
    win(app);
    with(app, |s| {
        let run = s.flow.run_mut().expect("a run");
        if let RunState::Reward(offer) = &run.state {
            run.state = RunState::Upgrade(offer.clone());
        }
        s.screen = Screen::Upgrade;
    });
}

fn lose(app: &mut App) {
    with(app, |s| {
        if let Some(g) = s.bout.game_mut() {
            g.set_outcome(Some(Outcome::Lost));
        }
        s.continue_run();
    });
}

/// The fight won, gone on to its reward by itself, then its board looked at.
fn board(app: &mut App) {
    with(app, |s| {
        if let Some(g) = s.bout.game_mut() {
            g.set_outcome(Some(Outcome::Won));
        }
    });
    super::settle(app);
    click(app, Target::Screen(Go::Over(OverGo::Board)));
}

/// A card of the hand clicked: its verbs asked.
fn held(app: &mut App) {
    let card = fight(app)
        .next_picks()
        .into_iter()
        .find(|i| matches!(i, presenter::Item::Hand(_)));
    let t = card.map(|c| super::super::targets(&fight(app), c)[0]);
    click(app, t.expect("a playable card"));
}
