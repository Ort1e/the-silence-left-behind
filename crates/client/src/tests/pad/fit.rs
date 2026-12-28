//! A phone's screens, laid out for real: no button over another, no text past its box or the screen.

use super::walk::spots;
use super::*;
use crate::features::report::Exported;
use crate::input::Clickable;
use crate::layout::Layout;
use crate::target::{Go, NavGo, OverGo};
use crate::tests::kit::{faults, walk_run};
use bevy::ui::UiGlobalTransform;
use presenter::Screen;
use std::ops::ControlFlow;

/// What a box may stick out by (design pixels): rounding.
const SLACK: f32 = 1.5;

/// Where a laid-out box is, in design pixels.
pub(in crate::tests) fn rect(n: &ComputedNode, g: &UiGlobalTransform) -> Rect {
    let k = n.inverse_scale_factor();
    Rect::from_center_size(g.translation * k, n.size() * k)
}

fn outside(inner: Rect, outer: Rect) -> bool {
    inner.min.x < outer.min.x - SLACK
        || inner.min.y < outer.min.y - SLACK
        || inner.max.x > outer.max.x + SLACK
        || inner.max.y > outer.max.y + SLACK
}

/// Part of a card of the hand: the hand stands below the screen's edge, its cards turned.
pub(in crate::tests) fn in_hand(w: &World, mut e: Entity) -> bool {
    loop {
        if w.get::<Clickable>(e)
            .is_some_and(|c| matches!(c.0, Target::Hand(_)))
        {
            return true;
        }
        match w.get::<ChildOf>(e) {
            Some(parent) => e = parent.parent(),
            None => return false,
        }
    }
}

/// Part of a scrolled list that is not in view (it comes with the scroll): its rect leaves the list's.
pub(in crate::tests) fn scrolled_out(w: &World, e: Entity, at: Rect) -> bool {
    let mut up = e;
    while let Some(parent) = w.get::<ChildOf>(up) {
        up = parent.parent();
        if w.get::<crate::input::scroll::Scrollable>(up).is_some()
            && let (Some(n), Some(g)) = (w.get::<ComputedNode>(up), w.get::<UiGlobalTransform>(up))
        {
            return outside(at, rect(n, g));
        }
    }
    false
}

/// Texts that leave their box or the screen (the layout's design screen).
pub(in crate::tests) fn texts(app: &mut App) -> Vec<String> {
    let mut out = Vec::new();
    let screen = Rect::from_corners(Vec2::ZERO, fight(app).layout.screen());
    let w = app.world_mut();
    let mut q = w.query::<(
        Entity,
        &Text,
        &ComputedNode,
        &UiGlobalTransform,
        Option<&ChildOf>,
    )>();
    // A box that clips shows only what fits (a card's name panel): what passes it isn't drawn.
    let mut boxes = w.query::<(&ComputedNode, &UiGlobalTransform, &Node)>();
    let texts: Vec<(String, Rect, Option<Entity>)> = q
        .iter(w)
        .filter(|(e, t, n, g, _)| {
            !t.0.is_empty()
                && n.size().y > 0.0
                && !in_hand(w, *e)
                && !scrolled_out(w, *e, rect(n, g))
        })
        .map(|(e, _, n, g, p)| {
            let said = crate::tests::kit::whole(w, e);
            (said, rect(n, g), p.map(ChildOf::parent))
        })
        .collect();
    for (text, at, parent) in texts {
        let name: String = text.chars().take(30).collect();
        if outside(at, screen) {
            out.push(format!("{name:?} leaves the screen: {at:?}"));
        }
        let held = parent.and_then(|p| boxes.get(w, p).ok());
        let held = held.filter(|(.., node)| node.overflow == Overflow::visible());
        if let Some((n, g, _)) = held {
            let room = rect(n, g);
            if outside(at, room) && room.height() > 0.0 {
                out.push(format!("{name:?} {at:?} overflows its box {room:?}"));
            }
        }
    }
    out
}

/// Buttons over one another, where they can be clicked. The cards of the hand fan out over one
/// another.
pub(in crate::tests) fn covers(app: &mut App) -> Vec<String> {
    let mut out = Vec::new();
    let all = spots(app);
    let w = app.world();
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            if scrolled_out(w, a.entity, a.rect) || scrolled_out(w, b.entity, b.rect) {
                continue;
            }
            let both = a.rect.intersect(b.rect);
            let fanned = matches!((a.target, b.target), (Target::Hand(_), Target::Hand(_)));
            if both.width() > SLACK && both.height() > SLACK && !fanned {
                out.push(format!(
                    "{:?} {:?} covers {:?} {:?}",
                    a.target, a.rect, b.target, b.rect
                ));
            }
        }
    }
    out
}

fn fresh() -> Fight {
    let mut f = Fight::open(test_content().clone(), true).instant();
    f.session
        .mirror
        .set_limits(crate::tests::challenge::small());
    f
}

/// A phone's window, in the compact layout.
fn phone(f: Fight) -> App {
    let (mut app, _) = laid_out_in(f, (844, 390));
    fight(&mut app).set_layout(Layout::Compact);
    frames(&mut app, 3);
    wait_for_cards(&mut app);
    app
}

/// A run, on its map.
fn run(seed: u64) -> App {
    phone(crate::tests::kit::started(fresh(), seed))
}

fn show(app: &mut App, name: &str, bad: &mut Vec<String>) {
    fight(app).touched();
    frames(app, 3);
    wait_for_cards(app);
    bad.extend(faults(app).into_iter().map(|m| format!("{name}: {m}")));
}

fn none(bad: Vec<String>) {
    assert!(bad.is_empty(), "{} faults:\n{}", bad.len(), bad.join("\n"));
}

/// The report, in both languages, with each kind of line under its buttons (a path is long).
#[test]
fn the_phone_report_fits() {
    let path = "/home/someone/.local/share/the-silence-left-behind/report-2026-12-09.txt";
    let mut bad = Vec::new();
    for french in [false, true] {
        for done in [
            None,
            Some(Exported::Copied),
            Some(Exported::SendFailed(
                "io: failed to lookup address information".into(),
            )),
            Some(Exported::Insecure),
            Some(Exported::Saved(path.into())),
            Some(Exported::SaveFailed(
                "Permission denied (os error 13)".into(),
            )),
        ] {
            let mut f = fresh();
            if french {
                f.session.switch_language();
            }
            let mut app = phone(f);
            fight(&mut app).click(Target::Screen(Go::Over(OverGo::Report)));
            let panel = fight(&mut app)
                .nav
                .report_mut()
                .map(|p| p.done = done.clone());
            assert!(panel.is_some(), "the report is open");
            show(&mut app, &format!("fr={french} {done:?}"), &mut bad);
        }
    }
    none(bad);
}

#[test]
fn every_section_of_the_phone_guide_fits() {
    let mut f = fresh();
    f.session.open_guide();
    let mut app = phone(f);
    let mut bad = Vec::new();
    let sections = fight(&mut app).session.content.help.sections.len();
    for section in 0..sections {
        fight(&mut app).click(Target::Screen(Go::Nav(NavGo::GuideSection(section))));
        show(&mut app, &format!("guide {section}"), &mut bad);
    }
    none(bad);
}

/// Whole runs: the map, each fight, reward, chest, rest and event as they come.
#[test]
fn the_phone_screens_of_a_run_fit() {
    let mut bad = Vec::new();
    for seed in 1..6 {
        let mut app = run(seed);
        walk_run(&mut app, 70, |app, step, screen| {
            show(
                app,
                &format!("seed {seed} step {step} {screen:?}"),
                &mut bad,
            );
            let mut f = fight(app);
            let s = &mut f.session;
            match screen {
                Screen::Map => {
                    let node = s.flow.run().expect("a run").choices()[0];
                    s.pick_node(node);
                }
                Screen::Fight => s.win_fight(20),
                Screen::Reward => s.take_rewards(),
                Screen::Chest => s.leave_chest(),
                Screen::Rest => s.leave_rest(),
                Screen::Shop => s.leave_shop(),
                Screen::Upgrade => {
                    s.flow.pick_upgrade(0);
                    s.take_upgrade();
                }
                _ => return ControlFlow::Break(()),
            }
            ControlFlow::Continue(())
        });
    }
    bad.sort();
    bad.dedup_by_key(|m| m.split_once(": ").map(|(_, rest)| rest.to_owned()));
    none(bad);
}
