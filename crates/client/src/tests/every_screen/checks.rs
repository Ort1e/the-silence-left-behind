//! The checks run on every screen of the table, one function each. Each returns its faults.

use super::super::frame;
use super::super::pad::{fit, walk};
use super::openers::{Case, Group};
use super::{fight, settle, state};
use crate::input::Clickable;
use crate::input::pad::Spot;
use crate::layout::action_bar;
use crate::look::button::Button;
use crate::screens::map::Legend;
use crate::target::{Go, Key, NavGo, OverGo, Route, RunGo, Target};
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;

type Faults = Vec<(&'static str, String)>;

/// Opens the case and runs every check on it; Back and the leaks last, as they leave it.
pub(super) fn all(app: &mut App, case: &Case) -> Faults {
    (case.before)(app);
    let from = state(&fight(app));
    (case.open)(app);
    let mut out: Faults = Vec::new();
    let mut put = |check: &'static str, faults: Vec<String>| {
        out.extend(faults.into_iter().map(|f| (check, f)));
    };
    // Let cards finish baking and other redraws settle before checking the final layout.
    super::calm(app);
    let spots = walk::spots(app);
    put("opens", opens(app, case, &spots));
    put("no duplicates", duplicates(app, &spots));
    put("no overlap", fit::covers(app));
    put("no overlap", inside(app));
    if case.group == Group::Fight {
        put("no overlap", phases_clear(app));
    }
    if case.group != Group::Fight {
        put("spec rects", frame::spec(app));
    }
    super::calm(app);
    put("legend holds its rows", legend(app));
    put("text fits", fit::texts(app));
    put("text cut", super::text::cut(app));
    put("text at floor", super::text::floor(app));
    put("text over text", super::text::crossing(app));
    put("no raw ids", raw(app));
    put("no dead buttons", dead(app));
    put("controller", crate::tests::kit::unreached(app));
    out.extend(back(app, case, &from));
    out
}

/// Two rects the same but for rounding.
fn same(a: Rect, b: Rect) -> bool {
    (a.min - b.min).abs().max_element() < 1.0 && (a.max - b.max).abs().max_element() < 1.0
}

/// The ways out of a panel or a question that is not on the ActionBar.
const OUT: [Go; 4] = [
    Go::Nav(NavGo::Back),
    Go::Nav(NavGo::Menu),
    Go::Over(OverGo::RunMenu),
    Go::Over(OverGo::AbandonNo),
];

/// Check 1: What should be open is, with a way out: Back or a main control at its rect, or a panel's
/// own (the fight has its own).
fn opens(app: &mut App, case: &Case, spots: &[Spot]) -> Vec<String> {
    let mut out = Vec::new();
    let now = state(&fight(app));
    if now != case.shows {
        out.push(format!("{now} is open, not {}", case.shows));
    }
    let ends = [action_bar::back(), action_bar::main()];
    let at_end = spots.iter().any(|s| {
        ends.iter().any(|&e| same(s.rect, e)) || OUT.map(Target::Screen).contains(&s.target)
    });
    if case.group != Group::Fight && !at_end {
        let shown: Vec<Target> = spots.iter().map(|s| s.target).collect();
        out.push(format!("no Back nor main control at its rect: {shown:?}"));
    }
    out
}

/// Book navigation may intentionally repeat a target: a contents entry and a footer arrow both
/// open the same spread, and the persistent Contents button repeats a footer's destination.
fn book_navigation(target: &Target) -> bool {
    matches!(
        target,
        Target::Screen(Go::Nav(
            NavGo::CollectionPage(_)
                | NavGo::CollectionContents
                | NavGo::CollectionCover
                | NavGo::BinderPage(_)
                | NavGo::BinderContents
                | NavGo::BinderCover
                | NavGo::PowersPage(_)
                | NavGo::PowersContents
                | NavGo::PowersCover
                | NavGo::GuideSection(_)
                | NavGo::GuideContents
                | NavGo::GuideCover
        ))
    )
}

/// Check 2: No two buttons for one target, nor two at one place. The ActionBar's Back may repeat a
/// button of the RunBar (spec): the run menu when there is nothing to go back to, an overlay's
/// own chip that closes it.
fn duplicates(app: &mut App, spots: &[Spot]) -> Vec<String> {
    let back = action_bar::back();
    let book_screen = fight(app).open_book().is_some();
    let mut out = Vec::new();
    for (i, a) in spots.iter().enumerate() {
        for b in &spots[i + 1..] {
            let at_back = same(a.rect, back) || same(b.rect, back);
            let is_allowed = book_screen && book_navigation(&a.target) && a.target == b.target;
            if a.target == b.target && !at_back && !is_allowed {
                out.push(format!("{:?} twice: {:?} {:?}", a.target, a.rect, b.rect));
            } else if same(a.rect, b.rect) {
                out.push(format!("{:?} and {:?} at {:?}", a.target, b.target, a.rect));
            }
        }
    }
    out
}

/// Check 3: Every button shown has a size and lies inside the window. A hand card stands below the
/// edge, its top showing.
fn inside(app: &mut App) -> Vec<String> {
    let screen = Rect::from_corners(Vec2::ZERO, crate::layout::TABLE.screen);
    let w = app.world_mut();
    let mut q = w.query::<(
        Entity,
        &Clickable,
        &ComputedNode,
        &UiGlobalTransform,
        &InheritedVisibility,
    )>();
    let mut out = Vec::new();
    for (e, c, n, g, v) in q.iter(w) {
        if !v.get() || matches!(c.0, Target::Hand(_) | Target::Row(..)) {
            continue;
        }
        let r = fit::rect(n, g);
        if fit::scrolled_out(w, e, r) {
            continue;
        }
        if r.width() <= 0.0 || r.height() <= 0.0 {
            out.push(format!("{:?} has no size", c.0));
        } else if !screen.contains(r.min + 1.0) || !screen.contains(r.max - 1.0) {
            out.push(format!("{:?} {r:?} leaves the window", c.0));
        }
    }
    out
}

/// A language key (`a.b_c`) or a `{placeholder}` left in a text.
fn raw_text(t: &str) -> bool {
    let key = t.contains('.')
        && !t.starts_with('.')
        && !t.ends_with('.')
        && t.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "._".contains(c));
    key || t.contains('{') || t.contains('}')
}

/// Check 5: No text drawn is an id or a placeholder.
fn raw(app: &mut App) -> Vec<String> {
    let w = app.world_mut();
    let mut q = w.query::<(&Text, &InheritedVisibility)>();
    // An empty text draws nothing (a HUD line waiting for its words): not a fault. Its node's height
    // depends on the fonts of the machine, so it must not decide anything.
    q.iter(w)
        .filter(|(t, v)| v.get() && raw_text(t.0.trim()))
        .map(|(t, _)| format!("{:?}", t.0))
        .collect()
}

/// Drawn as it is whether it can be clicked or not: a card of a list only tells about itself under
/// the pointer; a node of a map or a route glows only when it can be picked.
fn told(go: Go) -> bool {
    matches!(
        go,
        Go::Over(OverGo::Look(_))
            | Go::Nav(NavGo::Entry(_))
            | Go::Run(RunGo::Node(_))
            | Go::Route(Route::Stop(_))
    )
}

/// Check 6: Every screen button that can be reached and is drawn on does something.
fn dead(app: &mut App) -> Vec<String> {
    let mut out = Vec::new();
    let spots = walk::spots(app);
    for s in &spots {
        let Target::Screen(go) = s.target else {
            continue;
        };
        let on = app.world().get::<Button>(s.entity).is_none_or(|b| b.on);
        if on && !told(go) && !fight(app).can(go) {
            out.push(format!("{go:?} is drawn on and does nothing"));
        }
    }
    out
}

fn nodes(app: &mut App) -> usize {
    let w = app.world_mut();
    w.query::<&Node>().iter(w).count()
}

/// Checks 7 and 8: Drawn again, nothing is left over; Esc goes where the table says. Opened again from
/// there, as many nodes; the Back button goes there too.
fn back(app: &mut App, case: &Case, from: &str) -> Faults {
    let mut out: Faults = Vec::new();
    let n = nodes(app);
    settle(app);
    let again = nodes(app);
    if again != n {
        out.push(("no leaks", format!("{n} nodes, then {again} drawn again")));
    }
    fight(app).key(Key::Cancel);
    settle(app);
    let now = state(&fight(app));
    if now != case.esc {
        out.push(("back", format!("Esc leads to {now}, not {}", case.esc)));
    }
    if now != from || now == case.shows {
        return out;
    }
    (case.open)(app);
    let reopened = nodes(app);
    if reopened != n {
        out.push(("no leaks", format!("{n} nodes, then {reopened} reopened")));
    }
    let backs = walk::spots(app);
    if backs
        .iter()
        .any(|s| s.target == Target::Screen(Go::Nav(NavGo::Back)))
    {
        fight(app).click(Target::Screen(Go::Nav(NavGo::Back)));
        settle(app);
        let now = state(&fight(app));
        if now != case.esc {
            out.push(("back", format!("Back leads to {now}, not {}", case.esc)));
        }
    }
    out
}

/// The phase pills show but do not click, so `covers` never sees them: they stay in their box and off
/// every button.
/// The phases keep clear of every button, those that do nothing now too.
pub(super) fn phases_clear(app: &mut App) -> Vec<String> {
    use crate::fight::phases::{Phases, Pill};
    let w = app.world_mut();
    let mut q = w
        .query_filtered::<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<Button>>(
        );
    let buttons: Vec<Rect> = q
        .iter(w)
        .filter(|(n, _, v)| v.get() && n.size().y > 0.0)
        .map(|(n, g, _)| fit::rect(n, g))
        .collect();
    let mut boxes = w.query_filtered::<(&ComputedNode, &UiGlobalTransform), With<Phases>>();
    let Some(column) = boxes.iter(w).next().map(|(n, g)| fit::rect(n, g)) else {
        return Vec::new();
    };
    let mut pills =
        w.query_filtered::<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<Pill>>();
    let mut out = Vec::new();
    for (n, g, v) in pills.iter(w) {
        if !v.get() {
            continue;
        }
        let pill = fit::rect(n, g);
        if pill.max.y > column.max.y + 1.0 {
            out.push(format!("a phase {pill:?} runs out of its box {column:?}"));
        }
        for &button in &buttons {
            let both = pill.intersect(button);
            if both.width() > 1.0 && both.height() > 1.0 {
                out.push(format!("a phase {pill:?} covers a button {button:?}"));
            }
        }
    }
    out
}

/// The map legend's rows and dots, all inside its box: the box clips, and a dot is no text.
fn legend(app: &mut App) -> Vec<String> {
    let w = app.world_mut();
    let mut q = w.query_filtered::<Entity, With<Legend>>();
    let mut todo: Vec<Entity> = q.iter(w).collect();
    let mut out = Vec::new();
    while let Some(panel) = todo.pop() {
        let mut nodes = w.query::<(&ComputedNode, &UiGlobalTransform)>();
        let Ok((n, g)) = nodes.get(w, panel) else {
            continue;
        };
        let room = fit::rect(n, g).inflate(1.5);
        let mut under: Vec<Entity> = w
            .get::<Children>(panel)
            .into_iter()
            .flatten()
            .copied()
            .collect();
        while let Some(e) = under.pop() {
            under.extend(w.get::<Children>(e).into_iter().flatten().copied());
            let Ok((n, g)) = nodes.get(w, e) else {
                continue;
            };
            let at = fit::rect(n, g);
            if !(room.contains(at.min) && room.contains(at.max)) {
                out.push(format!("{at:?} leaves the legend {room:?}"));
            }
        }
    }
    out
}
