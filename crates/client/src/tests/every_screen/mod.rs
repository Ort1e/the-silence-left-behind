//! Every screen, overlay and fight state, laid out for real, in every
//! language and text size: the same checks on each (`checks.rs`). The table of screens is `openers.rs`;
//! one test per window, language and text size (`cells.rs`).

pub(crate) mod cells;
mod checks;
mod coverage;
mod elite;
mod five_offers;
mod gear;
mod openers;
mod states;
mod text;

use super::pad::{frames, laid_out_in, wait_for_cards};
use super::{challenge, fight, test_content};
use crate::state::Fight;
use bevy::prelude::*;
use duel_core::{Content, Lang};
use openers::{CASES, Case};
use presenter::nav::Sheet;

/// What is open: the screen, and what is over it.
pub(super) fn state(f: &Fight) -> String {
    let mut s = format!("{:?}", f.session.screen);
    let over = [
        (f.run_menu_over(), "tools"),
        (f.session.nav.has(Sheet::Deck), "deck"),
        (f.log_over(), "log"),
        (f.session.nav.has(Sheet::Board), "board"),
        (f.relics_over(), "relics"),
        (f.traveler_over(), "traveler"),
        (f.session.nav.has(Sheet::Report), "report"),
        (f.session.nav.has(Sheet::Abandon), "confirm"),
        (f.session.nav.has(Sheet::Options), "options"),
        (f.session.nav.has(Sheet::Help), "help"),
        (f.session.nav.has(Sheet::Guide), "guide"),
    ];
    for (on, name) in over {
        if on {
            s = format!("{s}+{name}");
        }
    }
    s
}

/// Redrawn and laid out.
pub(super) fn settle(app: &mut App) {
    fight(app).touched();
    frames(app, 3);
    wait_for_cards(app);
    calm(app);
}

/// Frames until the screen has stopped being drawn again (cards finish baking and other redraws settle).
pub(super) fn calm(app: &mut App) {
    let mut still = 0;
    for _ in 0..300 {
        let before = fight(app).revision();
        frames(app, 1);
        still = if fight(app).revision() == before {
            still + 1
        } else {
            0
        };
        if still >= 12 {
            return;
        }
    }
}

/// A fresh game on its menu, in this language.
fn fresh(c: &Content, lang: Lang) -> Fight {
    let mut f = Fight::open(c.clone(), true).instant();
    f.session.mirror.set_limits(challenge::small());
    f.session.keeper.save.progress.tutorial_done = true;
    f.session
        .set_analytics(presenter::save::AnalyticsConsent::Declined);
    f.session.set_text_size(cells::text_size());
    while f.session.lang() != lang {
        f.session.switch_language();
    }
    f
}

/// A window, with its first game on the menu. One per size and language: the card art is baked once,
/// here, and kept for the cases that follow, which don't wait for it again.
fn opened(c: &Content, size: (u32, u32), lang: Lang) -> App {
    let (mut app, _) = laid_out_in(fresh(c, lang), size);
    settle(&mut app);
    app
}

/// The next case in the same window: a new game on its menu, as `opened` leaves it.
fn restarted(app: &mut App, c: &Content, lang: Lang) {
    app.insert_resource(crate::Playing(fresh(c, lang)));
    fight(app).touched();
    frames(app, 5);
}

/// The table names each case once, so that a fault says which.
#[test]
fn the_cases_have_their_own_names() {
    let mut names: Vec<&str> = CASES.iter().map(|c: &Case| c.name).collect();
    names.sort_unstable();
    let n = names.len();
    names.dedup();
    assert_eq!(names.len(), n);
}
