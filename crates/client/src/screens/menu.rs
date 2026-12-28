//! The start menu.

use super::{column, frame};
use crate::layout::menu::{INTRO, area};
use crate::layout::{Layout, action_bar};
use crate::look::button::big;
use crate::look::icons::Icons;
use crate::look::theme::{self, text};
use crate::place;
use crate::state::{Fight, play_quits};
use crate::target::{ChallengeGo, Go, NavGo, OverGo, RunGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::MenuView;

/// A column of buttons as wide as each other.
pub fn buttons(
    c: &mut ChildSpawnerCommands,
    r: Rect,
    fill: impl FnOnce(&mut ChildSpawnerCommands),
) {
    c.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(12.0),
            ..place(r)
        },
        Pickable::IGNORE,
        crate::look::shrink::Shrink,
    ))
    .with_children(fill);
}

/// Buttons of a menu column on one row, as wide as each other.
pub fn side_by_side<const N: usize>(c: &mut ChildSpawnerCommands, items: [(String, Go); N]) {
    let row = Node {
        column_gap: px(12.0),
        ..default()
    };
    c.spawn((row, Pickable::IGNORE)).with_children(|c| {
        for (label, go) in items {
            // The row stretches them all to its tallest: a label on two lines raises the others too.
            big(c, &label, Target::Screen(go))
                .entry::<Node>()
                .and_modify(|mut n| {
                    n.flex_grow = 1.0;
                    n.flex_basis = px(0.0);
                });
        }
    });
}

/// The column's end: side by side on a phone, which has no room for one more row.
fn reset_and_quit(c: &mut ChildSpawnerCommands, l: Layout, (reset, quit): (String, String)) {
    let items = [
        (reset, Go::Nav(NavGo::AskReset)),
        (quit, Go::Nav(NavGo::Quit)),
    ];
    if l.compact() && play_quits() {
        return side_by_side(c, items);
    }
    let shown = if play_quits() { 2 } else { 1 };
    for (label, go) in items.into_iter().take(shown) {
        big(c, &label, Target::Screen(go));
    }
}

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    frame::base(c, f);
    let layout = f.layout;
    let v = MenuView::of(&f.session, crate::VERSION);
    if v.analytics.is_none() {
        frame::banner(c, f, crate::NAME);
        let intro = layout.pick(INTRO, Rect::new(10.0, 80.0, 1160.0, 112.0));
        c.spawn(column(intro))
            .with_child(text(v.intro, theme::BODY, theme::MUTED));
    }
    if let Some(prompt) = v.analytics {
        // Analytics consent replaces the menu's title, introduction and buttons until answered.
        frame::banner(c, f, &prompt.title);
        let body_area = layout.pick(
            Rect::new(160.0, 340.0, 1760.0, 500.0),
            Rect::new(10.0, 80.0, 1160.0, 300.0),
        );
        c.spawn(column(body_area))
            .with_child(text(prompt.body, theme::BODY, theme::TEXT));
        let r = layout.pick(
            Rect::new(660.0, 540.0, 1260.0, 704.0),
            Rect::new(345.0, 310.0, 825.0, 434.0),
        );
        buttons(c, r, |c| {
            big(
                c,
                &prompt.decline,
                Target::Screen(Go::Nav(NavGo::AnalyticsDecline)),
            );
            big(
                c,
                &prompt.accept,
                Target::Screen(Go::Nav(NavGo::AnalyticsAccept)),
            );
        });
    } else {
        buttons(c, area(layout), |c| {
            let item = |c: &mut ChildSpawnerCommands, s: &str, go: Go| {
                big(c, s, Target::Screen(go));
            };
            if let Some(resume) = &v.resume {
                item(c, resume, Go::Run(RunGo::ContinueRun));
            }
            side_by_side(
                c,
                [
                    (v.new_run, Go::Nav(NavGo::NewRun)),
                    (v.daily, Go::Challenge(ChallengeGo::Daily)),
                    (v.records, Go::Challenge(ChallengeGo::Records)),
                ],
            );
            // Side by side: the dev build's menu has no room for one more row.
            side_by_side(
                c,
                [
                    (v.options, Go::Nav(NavGo::Options)),
                    (v.collection, Go::Nav(NavGo::Collection)),
                ],
            );
            side_by_side(
                c,
                [
                    (v.help, Go::Nav(NavGo::Guide)),
                    (v.tutorial, Go::Nav(NavGo::Tutorial)),
                    (v.credits, Go::Nav(NavGo::Credits)),
                ],
            );
            reset_and_quit(c, layout, (v.reset, v.quit));
        });
    }
    if let Some(notice) = v.notice {
        c.spawn(column(action_bar::middle(layout))).with_child(text(
            notice,
            theme::BODY,
            theme::error(),
        ));
    }
    // The version opens every release's patch notes; the report is at the other end.
    let notes = (v.notes, Target::Screen(Go::Nav(NavGo::Notes)));
    let report = (v.report, Target::Screen(Go::Over(OverGo::Report)));
    frame::ends(c, f, icons, (notes, report));
}
