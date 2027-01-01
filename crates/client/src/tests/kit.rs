//! Helpers the test files share: one copy each.

use super::french::english_only;
use super::pad::fit;
use super::pad::walk::{paths, spots};
use super::{app, fight, test_content};
use crate::input::Clickable;
use crate::screens::Layer;
use crate::screens::frame::FightBar;
use crate::state::Fight;
use crate::target::{Go, Key, NavGo, OverGo, RunGo, Target};
use bevy::prelude::*;
use duel_core::Lang;
use duel_core::run::Run;
use presenter::nav::Sheet;
use presenter::{Screen, Store};
use std::ops::ControlFlow;
use std::path::PathBuf;

/// A key press, then a frame.
pub fn key(app: &mut App, k: Key) {
    fight(app).key(k);
    app.update();
}

/// The screen the session is on.
pub fn screen(app: &mut App) -> Screen {
    fight(app).session.screen
}

/// Every text on screen.
pub fn texts(app: &mut App) -> Vec<String> {
    let w = app.world_mut();
    let mut q = w.query_filtered::<Entity, With<Text>>();
    let found: Vec<Entity> = q.iter(w).collect();
    found.into_iter().map(|e| whole(w, e)).collect()
}

/// A text with its spans: a rules text has one for each keyword.
pub fn whole(w: &World, e: Entity) -> String {
    let mut said = w.get::<Text>(e).map_or_else(String::new, |t| t.0.clone());
    for k in w.get::<Children>(e).into_iter().flat_map(Children::iter) {
        said.extend(w.get::<TextSpan>(k).map(|s| s.0.as_str()));
    }
    said
}

/// Every target a click can reach.
pub fn targets(app: &mut App) -> Vec<Target> {
    let w = app.world_mut();
    w.query::<&Clickable>().iter(w).map(|c| c.0).collect()
}

/// Is a button to this screen drawn?
pub fn drawn(app: &mut App, go: Go) -> bool {
    targets(app).contains(&Target::Screen(go))
}

/// A save file of this test, removed at the end.
pub struct File(PathBuf);

impl File {
    /// No file yet.
    pub fn new(name: &str) -> File {
        let file = File::path(name);
        let _ = std::fs::remove_file(&file.0);
        file
    }

    /// A file with this text in it.
    pub fn saved(name: &str, text: &str) -> File {
        let file = File::path(name);
        std::fs::write(&file.0, text).expect("written");
        file
    }

    fn path(name: &str) -> File {
        let name = format!("silence-client-{}-{name}.ron", std::process::id());
        File(std::env::temp_dir().join(name))
    }

    /// The game before it is shown, keeping its save in this file.
    pub fn fight(&self) -> Fight {
        let mut f = Fight::open(test_content().clone(), true).instant();
        f.session.keep_in(Store::File(self.0.clone()));
        f
    }

    /// The game as it starts: the save read.
    pub fn open(&self) -> App {
        app(self.fight())
    }

    /// The file itself.
    pub fn path_buf(&self) -> &PathBuf {
        &self.0
    }
}

impl Drop for File {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// A run's fight, seeded, on its map: the start of every test that plays a run.
pub fn started(mut f: Fight, seed: u64) -> Fight {
    f.session.setup.seed = seed.to_string();
    f.session.start_run();
    f
}

/// Walks a run: at most `steps` times, hands the screen it is on to `at`, which acts on it (its step number
/// comes with it) and says whether to go on. Returns how many steps were taken.
pub fn walk_run(
    app: &mut App,
    steps: usize,
    mut at: impl FnMut(&mut App, usize, Screen) -> ControlFlow<()>,
) -> usize {
    for step in 0..steps {
        let on = screen(app);
        if at(app, step, on).is_break() {
            return step;
        }
    }
    steps
}

/// Clicks a screen button: it must be there, and do something.
pub(in crate::tests) fn go(app: &mut App, go: Go) {
    let w = app.world_mut();
    let mut q = w.query::<&Clickable>();
    let mut there = q.iter(w).any(|c| c.0 == Target::Screen(go));
    // A tool of the run: behind the run-menu button.
    if !there && fight(app).can(Go::Over(OverGo::RunMenu)) {
        fight(app).click(Target::Screen(Go::Over(OverGo::RunMenu)));
        app.update();
        let w = app.world_mut();
        there = q.iter(w).any(|c| c.0 == Target::Screen(go));
    }
    assert!(there && fight(app).can(go), "{go:?}");
    fight(app).click(Target::Screen(go));
    app.update();
}

/// Opens the help, which is on screen, on a section by its content table.
pub(in crate::tests) fn section(app: &mut App, i: usize) {
    go(app, Go::Nav(NavGo::GuideContents));
    go(app, Go::Nav(NavGo::GuideSection(i)));
}

pub(in crate::tests) fn layers(app: &mut App) -> usize {
    let w = app.world_mut();
    w.query::<&Layer>().iter(w).count()
}

/// A run up to its map.
pub(in crate::tests) fn run(seed: u64) -> App {
    app(started(
        Fight::open(test_content().clone(), true).instant(),
        seed,
    ))
}

/// Plays the open event with clicks: the choice of this parity, going back once from a removal.
/// Walks the map to the next fight: a fight node if one is offered, else the first node; events are
/// played with `event_seed`, a chest gives its relic, a rest site is rested at.
pub(in crate::tests) fn walk_to_fight(app: &mut App, event_seed: u64) {
    while fight(app).session.screen != Screen::Fight {
        let next = {
            let f = fight(app);
            let run = f.session.flow.run().expect("a run");
            let choices = run.choices();
            let is_fight = |n: &presenter::NodeRef| {
                run.map.node(*n).map(|n| n.kind) == Some(presenter::NodeKind::Fight)
            };
            choices.iter().copied().find(is_fight).unwrap_or(choices[0])
        };
        go(app, Go::Run(RunGo::Node(next)));
        let screen = fight(app).session.screen;
        match screen {
            Screen::Event => play_event(app, event_seed),
            Screen::Chest if fight(app).can(Go::Run(RunGo::TakeRelic)) => {
                go(app, Go::Run(RunGo::TakeRelic));
            }
            Screen::Chest => go(app, Go::Run(RunGo::Leave)),
            Screen::Rest => play_campfire(app, true),
            Screen::Shop => go(app, Go::Run(RunGo::LeaveShop)),
            _ => {}
        }
    }
}

pub(in crate::tests) fn play_event(app: &mut App, seed: u64) {
    let choice = (seed % 2) as usize;
    assert!(
        !fight(app).can(Go::Run(RunGo::Leave)),
        "a choice to make first"
    );
    go(app, Go::Run(RunGo::EventChoice(choice)));
    if fight(app).can(Go::Nav(NavGo::Back)) {
        fight(app).key(Key::Cancel);
        app.update();
        go(app, Go::Run(RunGo::EventChoice(choice)));
    }
    // Card picks and further pages, to the way out (a page asks at most three times).
    for _ in 0..3 {
        // A swap asks twice: the card to give up, then the one offered.
        pick_cards(app);
        pick_cards(app);
        let next = [choice, 0]
            .into_iter()
            .map(|i| Go::Run(RunGo::EventChoice(i)))
            .find(|&g| fight(app).can(g));
        match next {
            Some(g) if fight(app).session.screen == Screen::Event => go(app, g),
            _ => break,
        }
    }
    if fight(app).session.screen == Screen::Event {
        go(app, Go::Run(RunGo::Leave));
    }
    // No power left to give: a card reward, none taken.
    if fight(app).session.screen == Screen::Reward {
        go(app, Go::Run(RunGo::Take));
    }
}

/// Picks every card offered, then takes the last one; nothing if no card is asked for.
pub(in crate::tests) fn pick_cards(app: &mut App) {
    let all = 0..fight(app).session.content.cards.cards.len();
    let offered: Vec<_> = all
        .filter(|&c| fight(app).can(Go::Run(RunGo::PickCard(c))))
        .collect();
    if !offered.is_empty() {
        assert!(
            !fight(app).can(Go::Run(RunGo::TakeCard)) && !fight(app).can(Go::Run(RunGo::Leave))
        );
        for &c in &offered {
            go(app, Go::Run(RunGo::PickCard(c)));
            assert!(fight(app).chosen(Go::Run(RunGo::PickCard(c))));
        }
        let last = offered[offered.len() - 1];
        go(app, Go::Run(RunGo::PickCard(last)));
        assert!(!fight(app).can(Go::Run(RunGo::TakeCard)), "unpicked");
        go(app, Go::Run(RunGo::PickCard(last)));
        go(app, Go::Run(RunGo::TakeCard));
    }
}

/// Plays the open campfire with clicks: rests, or goes back once from the card swap, then swaps.
pub(in crate::tests) fn play_campfire(app: &mut App, rest: bool) {
    assert!(
        !fight(app).can(Go::Run(RunGo::Leave)),
        "a choice to make first"
    );
    fight(app).key(Key::Enter);
    app.update();
    assert!(
        fight(app).can(Go::Run(RunGo::Rest)),
        "Enter chooses nothing"
    );
    let run = fight(app).session.flow.run().cloned().expect("a run");
    if rest {
        go(app, Go::Run(RunGo::Rest));
    } else {
        go(app, Go::Run(RunGo::Prepare));
        assert!(!fight(app).can(Go::Run(RunGo::Rest)));
        fight(app).key(Key::Cancel);
        app.update();
        go(app, Go::Run(RunGo::Prepare));
        // The card to give up, then the offer: back to the list from it, and again.
        pick_cards(app);
        fight(app).key(Key::Cancel);
        app.update();
        assert!(fight(app).can(Go::Run(RunGo::TakeCard)) || !fight(app).can(Go::Run(RunGo::Rest)));
        pick_cards(app);
        pick_cards(app);
    }
    let after = fight(app).session.flow.run().cloned().expect("a run");
    let size = |r: &Run, app: &mut App| r.deck(&fight(app).session.content).len();
    assert_eq!(size(&run, app), size(&after, app), "a swap keeps the size");
    assert!(rest || after.start_life == run.start_life);
    assert!(!fight(app).can(Go::Run(RunGo::Rest)) && !fight(app).can(Go::Run(RunGo::Prepare)));
    fight(app).key(Key::Enter);
    app.update();
    assert_eq!(fight(app).session.screen, Screen::Map);
}

/// Everything on screen can be reached with the D-pad, from wherever the focus is.
pub(in crate::tests) fn all_reached(app: &mut App, label: &str) {
    let lost = unreached(app);
    assert!(lost.is_empty(), "{label}: {}", lost.join("; "));
}

/// What the D-pad can't reach, from each box it can't be reached from.
pub(in crate::tests) fn unreached(app: &mut App) -> Vec<String> {
    let all = spots(app);
    if all.is_empty() {
        return vec!["nothing to focus".into()];
    }
    let mut out = Vec::new();
    for &from in &all {
        let found = paths(&all, from);
        let lost: Vec<Target> = all
            .iter()
            .zip(&found)
            .filter(|(_, p)| p.is_none())
            .map(|(s, _)| s.target)
            .collect();
        if !lost.is_empty() {
            out.push(format!("from {:?}: {lost:?}", from.target));
        }
    }
    out
}

/// What is wrong with the screen as it is laid out: its texts, its buttons.
pub(in crate::tests) fn faults(app: &mut App) -> Vec<String> {
    let mut out = fit::texts(app);
    out.extend(fit::covers(app));
    out
}

/// No English name on screen, if the game isn't in English. Closes the log: it stays English.
pub(in crate::tests) fn no_english_name(app: &mut App, label: &str) {
    fight(app).session.nav.close(Sheet::Log);
    fight(app).touched();
    app.update();
    let shown = texts(app);
    let f = fight(app);
    let lang = f.session.lang();
    if lang == Lang::En {
        return;
    }
    for (name, inside) in english_only(&f.session.content, lang) {
        let wrong = |t: &&String| **t == name || inside && t.contains(&name);
        let found = shown.iter().find(wrong);
        assert!(found.is_none(), "{label}: '{name}' in {found:?}");
    }
}

/// The rect a placed node was given, in design pixels.
pub(in crate::tests) fn placed(n: &Node) -> Rect {
    let px = |v: Val| match v {
        Val::Px(x) => x,
        other => panic!("not placed: {other:?}"),
    };
    let (x, y) = (px(n.left), px(n.top));
    Rect::new(x, y, x + px(n.width), y + px(n.height))
}

/// Every button drawn, by its target.
pub(in crate::tests) fn buttons(app: &mut App) -> Vec<(Target, Rect)> {
    let w = app.world_mut();
    let mut q = w.query::<(Entity, &Clickable, &Node)>();
    let all = q
        .iter(w)
        .filter(|(_, c, _)| matches!(c.0, Target::Screen(_)));
    // A scrolled map's nodes are placed in it, not on the screen.
    all.filter(|(e, _, n)| {
        n.position_type == PositionType::Absolute && !in_fight_bar(w, *e) && !scrolls(w, *e)
    })
    .map(|(_, c, n)| (c.0, placed(n)))
    .collect()
}

/// Part of a scrolled area.
fn scrolls(w: &World, e: Entity) -> bool {
    std::iter::successors(Some(e), |&e| w.get::<ChildOf>(e).map(ChildOf::parent))
        .any(|e| w.get::<crate::input::scroll::Scrollable>(e).is_some())
}

/// Part of the fight's RunBar, which waits under the screens laid over the fight.
pub(in crate::tests) fn in_fight_bar(w: &World, mut e: Entity) -> bool {
    loop {
        if w.get::<FightBar>(e).is_some() {
            return true;
        }
        match w.get::<ChildOf>(e) {
            Some(parent) => e = parent.parent(),
            None => return false,
        }
    }
}

impl crate::state::Fight {
    /// The engine's fight, for the tests' own questions.
    pub fn game(&self) -> Option<&duel_core::Game> {
        self.session.bout.game()
    }
}
