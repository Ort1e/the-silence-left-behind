//! The start menu.

use super::{column, frame};
use crate::layout::action_bar;
use crate::layout::menu::{INTRO, area};
use crate::look::button::{Role, big, with_icon};
use crate::look::icons::Icons;
use crate::look::theme::{self, text};
use crate::place;
use crate::state::{Fight, play_quits};
use crate::target::{ChallengeGo, Go, NavGo, OverGo, RunGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Destination;
use presenter::view::MenuView;

/// Between two rows.
const GAP: f32 = 16.0;

/// A column of buttons as wide as each other.
pub fn buttons(
    c: &mut ChildSpawnerCommands,
    r: Rect,
    fill: impl FnOnce(&mut ChildSpawnerCommands),
) {
    c.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(GAP),
            ..place(r)
        },
        Pickable::IGNORE,
        crate::look::shrink::Shrink,
    ))
    .with_children(fill);
}

/// A line of the menu: where it leads, its words, what a click does.
type Item = (Destination, String, Go);

/// Buttons on one row, as wide as each other.
fn row(c: &mut ChildSpawnerCommands, icons: &Icons, (role, size): (Role, f32), items: Vec<Item>) {
    let row = Node {
        column_gap: px(12.0),
        ..default()
    };
    c.spawn((row, Pickable::IGNORE)).with_children(|c| {
        for (place, label, go) in items {
            let target = Target::Screen(go);
            // The row stretches them all to its tallest: a label on two lines raises the others too.
            with_icon(c, icons, (place.icon(), &label), target, (role, size))
                .entry::<Node>()
                .and_modify(move |mut n| {
                    n.min_height = px(size * 2.6);
                    n.flex_grow = 1.0;
                    n.flex_basis = px(0.0);
                });
        }
    });
}

/// What leads on first, then what to play, what was found, how to play, and the rest smaller.
fn lines(c: &mut ChildSpawnerCommands, icons: &Icons, v: MenuView) {
    let (main, usual) = (
        (Role::Main, theme::HEADING),
        (Role::Secondary, theme::HEADING),
    );
    let new_run = (Destination::NewRun, v.new_run, Go::Nav(NavGo::NewRun));
    let mut play = vec![
        (
            Destination::Daily,
            v.daily,
            Go::Challenge(ChallengeGo::Daily),
        ),
        (
            Destination::Records,
            v.records,
            Go::Challenge(ChallengeGo::Records),
        ),
    ];
    let first = match v.resume {
        Some(words) => {
            play.insert(0, new_run);
            (Destination::Resume, words, Go::Run(RunGo::ContinueRun))
        }
        None => new_run,
    };
    row(c, icons, main, vec![first]);
    row(c, icons, usual, play);
    let found = vec![
        (Destination::Gear, v.gear, Go::Nav(NavGo::Binder)),
        (
            Destination::Collection,
            v.collection,
            Go::Nav(NavGo::Collection),
        ),
    ];
    row(c, icons, usual, found);
    let learn = vec![
        (Destination::Help, v.help, Go::Nav(NavGo::Guide)),
        (Destination::Tutorial, v.tutorial, Go::Nav(NavGo::Tutorial)),
    ];
    row(c, icons, usual, learn);
    let mut rest = vec![
        (Destination::Options, v.options, Go::Nav(NavGo::Options)),
        (Destination::Credits, v.credits, Go::Nav(NavGo::Credits)),
    ];
    if play_quits() {
        rest.push((Destination::Quit, v.quit, Go::Nav(NavGo::Quit)));
    }
    row(c, icons, (Role::Secondary, theme::BODY), rest);
}

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    frame::base(c);
    let mut v = MenuView::of(&f.session, crate::VERSION);
    let ends = (
        (
            Destination::Log,
            std::mem::take(&mut v.notes),
            Target::Screen(Go::Nav(NavGo::Notes)),
        ),
        (
            Destination::Report,
            std::mem::take(&mut v.report),
            Target::Screen(Go::Over(OverGo::Report)),
        ),
    );
    let notice = v.notice.take();
    if v.analytics.is_none() {
        frame::banner(c, crate::NAME);
        let intro = INTRO;
        c.spawn(column(intro))
            .with_child(text(v.intro.clone(), theme::BODY, theme::MUTED));
    }
    if let Some(prompt) = v.analytics.take() {
        // Analytics consent replaces the menu's title, introduction and buttons until answered.
        frame::banner(c, &prompt.title);
        let body_area = Rect::new(160.0, 340.0, 1760.0, 500.0);
        c.spawn(column(body_area))
            .with_child(text(prompt.body, theme::BODY, theme::TEXT));
        let r = Rect::new(660.0, 540.0, 1260.0, 720.0);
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
        buttons(c, area(), |c| lines(c, icons, v));
    }
    if let Some(notice) = notice {
        c.spawn(column(action_bar::middle()))
            .with_child(text(notice, theme::BODY, theme::error()));
    }
    // The version opens every release's patch notes; the report is at the other end.
    frame::ends(c, icons, ends);
}
