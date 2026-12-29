//! The screens that open over the menu or the fight.

use super::screen;
use client::features::report::Exported;
use client::state::Fight;
use client::target::{Go, NavGo, OverGo, Target};

/// `tutorial<n>`: the first-fight tutorial, `n` steps in.
fn tutorial(fight: &mut Fight, mode: &str) {
    fight.session.open_menu();
    fight.click(Target::Screen(Go::Nav(NavGo::Tutorial)));
    let steps: usize = mode.trim_start_matches("tutorial").parse().unwrap_or(0);
    for _ in 0..steps {
        while fight.session.bout.busy() {
            fight.click(Target::Next);
        }
        if fight.session.tutorial_reading() {
            fight.click(Target::TutorialRead);
        } else if let Some(i) = fight.session.demo_move() {
            fight.session.apply(i);
            fight.cancel();
            fight.resync();
        }
    }
    while fight.session.bout.busy() {
        fight.click(Target::Next);
    }
}

/// The screens that open over the menu or the fight as it is. False if `mode` is none of them.
pub(super) fn over_the_game(fight: &mut Fight, mode: &str) -> bool {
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
        // The help from Options > Controls.
        "help" => help(fight),
        "maphelp" => {
            screen(fight, "map");
            help(fight);
        }
        // The Tools panel over the fight.
        "tools" => fight.click(Target::Screen(Go::Over(OverGo::RunMenu))),
        "maptools" => {
            screen(fight, "map");
            fight.click(Target::Screen(Go::Over(OverGo::RunMenu)));
        }
        "report" | "reportsaved" => report(fight, mode),
        "collection" | "collectionrelics" | "binder" => {
            if mode == "binder" {
                super::fill_binders(&mut fight.session);
            }
            fight.session.open_menu();
            fight.click(Target::Screen(Go::Nav(NavGo::Collection)));
            let view = presenter::view::collection(&fight.session);
            // The one page of the classes' side with no card rows.
            let relics = view
                .pages
                .iter()
                .position(|p| p.rows.is_empty() && !p.enemy);
            // The binders follow the relics' page.
            let page = match mode {
                "collectionrelics" => relics,
                "binder" => relics.map(|i| i + 1),
                _ => None,
            };
            if let Some(i) = page {
                fight.click(Target::Screen(Go::Nav(NavGo::CollectionPage(i))));
            }
        }
        _ if mode.starts_with("tutorial") => tutorial(fight, mode),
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
