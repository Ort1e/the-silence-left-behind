//! A screen added without a case in the table fails to build.
//!
//! `covering` matches every `Screen` and every `Covering` with no wildcard: a new variant is a compile
//! error here until it names the case of `openers.rs` that opens it . The test
//! then checks that each named case exists and really shows that screen, so the answer cannot lie.

use super::openers::CASES;
use crate::state::Covering;
use presenter::Screen;

/// The case that opens this screen. No `_` arm: add the new variant's case in `openers.rs`, then here.
fn screen(s: Screen) -> &'static str {
    match s {
        Screen::Menu => "menu",
        Screen::NewRun => "new run",
        Screen::TutorialOffer => "tutorial offer",
        Screen::ChallengeOver => "record",
        Screen::Route => "route",
        Screen::ChallengeRecords => "records",
        Screen::ResetChallenge => "reset records",
        Screen::ResetProgress => "reset progress",
        Screen::Setup => "single fight",
        Screen::Map => "map",
        Screen::Inventory => "inventory",
        Screen::Traveler => "traveler",
        Screen::Fight => "fight",
        Screen::Reward => "reward",
        Screen::Chest => "chest",
        Screen::Rest => "rest",
        Screen::Event => "event",
        Screen::Shop => "shop",
        Screen::Upgrade => "upgrade",
        Screen::Gear => "boss gear",
        Screen::RunOver => "run over",
        Screen::Collection => "collection",
        Screen::Binder => "gear found",
        Screen::Powers => "powers",
        Screen::Notes => "notes",
        Screen::Credits => "credits",
    }
}

/// The case that opens this overlay.
fn overlay(o: Covering) -> &'static str {
    match o {
        Covering::Report => "report",
        Covering::Log => "journal",
        Covering::Relics => "relics",
        Covering::Traveler => "traveler, read",
        Covering::Deck => "deck",
        Covering::Board => "board",
        Covering::Options => "options",
        Covering::Help => "help",
        Covering::Guide => "guide",
        Covering::Screen(s) => screen(s),
    }
}

/// Every screen, for the test below. A new variant already fails to build in `screen`; add it here too.
const ALL: [Screen; 26] = [
    Screen::Menu,
    Screen::NewRun,
    Screen::TutorialOffer,
    Screen::ChallengeOver,
    Screen::Route,
    Screen::ChallengeRecords,
    Screen::ResetChallenge,
    Screen::ResetProgress,
    Screen::Setup,
    Screen::Map,
    Screen::Inventory,
    Screen::Traveler,
    Screen::Fight,
    Screen::Reward,
    Screen::Chest,
    Screen::Rest,
    Screen::Event,
    Screen::Shop,
    Screen::Upgrade,
    Screen::Gear,
    Screen::RunOver,
    Screen::Collection,
    Screen::Binder,
    Screen::Powers,
    Screen::Notes,
    Screen::Credits,
];

#[test]
fn every_screen_and_overlay_has_a_case() {
    let overlays = [
        Covering::Report,
        Covering::Log,
        Covering::Relics,
        Covering::Traveler,
        Covering::Deck,
        Covering::Board,
        Covering::Options,
        Covering::Help,
        Covering::Guide,
    ];
    let screens = ALL
        .into_iter()
        .map(|s| (format!("{s:?}"), screen(s), false));
    let covers = overlays
        .into_iter()
        .map(|o| (format!("{o:?}"), overlay(o), true));
    let mut bad = Vec::new();
    for (what, cover, over) in screens.chain(covers) {
        let name = cover;
        let Some(c) = CASES.iter().find(|c| c.name == name) else {
            bad.push(format!("{what}: no case called {name:?}"));
            continue;
        };
        // `super::state` reads `Screen` or `Screen+overlay`.
        let shown = if over {
            c.shows.ends_with(&format!("+{}", what.to_lowercase()))
        } else {
            c.shows == what
        };
        if !shown {
            bad.push(format!("{what}: case {name:?} shows {:?}", c.shows));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
