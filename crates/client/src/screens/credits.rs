//! The credits: one page over the menu, a panel of text; Back (or Esc, or Enter) returns to the menu.
//! The icon authors are read from the licence file (`presenter::credits`), the rest is in `data/lang`.

use super::frame;
use crate::layout::credits::{PAGE, PHONE_PAGE};
use crate::layout::sizes;
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::theme::{self, text};
use crate::place;
use crate::state::Fight;
use crate::target::{Go, NavGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::credits::icon_authors;
use presenter::text::Credits;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    frame::base(c, f);
    let s = &f.session;
    let size = f.layout.pick(theme::SCREEN, theme::HEADING);
    c.spawn((
        place(crate::layout::frame::title_at(f.layout)),
        Pickable::IGNORE,
        crate::look::shrink::Shrink,
    ))
    .with_child(text(s.say(Credits::Title), size, theme::selected()));
    let authors = icon_authors().join(", ");
    let sections = [
        (Credits::DesignHeading, vec![Credits::Design]),
        (Credits::IllustrationsHeading, vec![Credits::Illustrations]),
        (Credits::IconsHeading, vec![Credits::Icons { authors }]),
        (
            Credits::ToolsHeading,
            vec![
                Credits::Engine,
                Credits::Font,
                Credits::Sounds,
                Credits::Music,
            ],
        ),
    ];
    let area = f.layout.pick(PAGE, PHONE_PAGE);
    let gap = f.layout.pick(sizes::SPACE_S, 4.0);
    let mut page = c.spawn(panel::padded(area));
    page.entry::<Node>()
        .and_modify(move |mut n| n.row_gap = px(gap));
    page.with_children(|c| {
        for (heading, lines) in sections {
            c.spawn(text(s.say(heading), theme::HEADING, theme::selected()));
            for line in lines {
                let node = Node {
                    padding: UiRect::left(px(24.0)),
                    ..default()
                };
                c.spawn((node, Pickable::IGNORE)).with_child(text(
                    s.say(line),
                    theme::BODY,
                    theme::TEXT,
                ));
            }
        }
    });
    frame::action_bar(c, f, icons, Target::Screen(Go::Nav(NavGo::Back)), None);
}
