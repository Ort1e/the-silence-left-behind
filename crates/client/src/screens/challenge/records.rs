//! Every run recorded, the newest first, a page at a time, each opening its comparison; and the question before they
//! are erased.

use crate::layout::records::{LIST, PHONE_LIST};
use crate::look::button::{big, button, button_node};
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::theme::{self, text};
use crate::screens::{column, frame, menu};
use crate::state::Fight;
use crate::target::{ChallengeGo, Go, NavGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::{RecordsView, ResetRecordsView};

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    frame::base(c, f);
    let layout = f.layout;
    let v = RecordsView::of(&f.session, f.records_per_page());
    let title = crate::layout::frame::title_at(layout);
    let size = layout.pick(theme::SCREEN, theme::HEADING);
    c.spawn((
        crate::place(title),
        crate::look::shrink::Shrink,
        Pickable::IGNORE,
    ))
    .with_child(text(v.title, size, theme::selected()));
    let small = layout.pick(theme::BODY, theme::NOTE);
    c.spawn(panel::padded(layout.pick(LIST, PHONE_LIST)))
        .with_children(|c| {
            if let Some(empty) = v.empty {
                c.spawn(text(empty, theme::BODY, theme::MUTED));
            }
            for row in v.rows {
                let go = Go::Challenge(ChallengeGo::Record(row.index));
                let mut line = c.spawn(button_node(Target::Screen(go)));
                line.entry::<Node>().and_modify(|mut n| {
                    n.flex_direction = FlexDirection::Column;
                });
                line.with_children(|c| {
                    c.spawn(text(row.head, theme::BODY, theme::TEXT));
                    c.spawn(text(row.results, small, theme::MUTED));
                    if let Some(not_ranked) = row.not_ranked {
                        c.spawn(text(not_ranked, small, theme::error()));
                    }
                });
            }
            if let Some(reset) = v.reset {
                let go = Go::Challenge(ChallengeGo::AskResetRecords);
                button(c, &reset, Target::Screen(go), theme::BODY);
            }
        });
    let (at, all) = (v.at, v.all);
    let (older, newer) = if all > 1 {
        let before = (at > 0).then(|| {
            (
                v.previous,
                Target::Screen(Go::Challenge(ChallengeGo::RecordsPage(at - 1))),
            )
        });
        let after = (at + 1 < all).then(|| {
            (
                v.next,
                Target::Screen(Go::Challenge(ChallengeGo::RecordsPage(at + 1))),
            )
        });
        (before, after)
    } else {
        (None, None)
    };
    frame::action_bar(c, f, icons, Target::Screen(Go::Nav(NavGo::Back)), None);
    if all > 1 {
        frame::pager(c, f, icons, (older, newer), &v.page);
    }
}

pub fn reset(c: &mut ChildSpawnerCommands, f: &Fight) {
    let layout = f.layout;
    let v = ResetRecordsView::of(&f.session);
    frame::banner(c, f, &v.title);
    let words = crate::layout::frame::confirm_words(layout);
    c.spawn(column(words)).with_children(|c| {
        for line in v.lines {
            c.spawn(text(line, theme::TITLE, theme::TEXT));
        }
    });
    let all = crate::layout::menu::area(layout);
    let r = Rect {
        min: all.min + Vec2::Y * layout.pick(200.0, 150.0),
        ..all
    };
    menu::buttons(c, r, |c| {
        big(c, &v.cancel, Target::Screen(Go::Nav(NavGo::Back)));
        big(
            c,
            &v.erase,
            Target::Screen(Go::Challenge(ChallengeGo::ResetRecords)),
        );
    });
}
