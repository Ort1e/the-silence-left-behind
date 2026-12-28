//! The route of a record: the map as it was, the way taken, and what happened at the stop picked.

use crate::layout::route::{PHONE_STOP, PHONE_TABS, PHONE_TITLE, STOP, TABS, TITLE, route_area};
use crate::look::button::button;
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::theme::{self, text};
use crate::place;
use crate::screens::frame;
use crate::screens::map::nodes::{self, Drawn};
use crate::state::Fight;
use crate::target::{Go, NavGo, Route, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::text::Challenge;
use presenter::{Map, NodeRef};

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    frame::base(c, f);
    let s = &f.session;
    let Some(route) = &s.mirror.route() else {
        return;
    };
    let Some(leg) = route.legs.get(route.leg) else {
        return;
    };
    let (layout, compact) = (f.layout, f.layout.compact());
    let title = s.say(if route.bot {
        Challenge::BotRoute
    } else {
        Challenge::YourRoute
    });
    c.spawn((
        place(layout.pick(TITLE, PHONE_TITLE)),
        crate::look::shrink::Shrink,
        Pickable::IGNORE,
    ))
    .with_child(text(
        title,
        layout.pick(theme::SCREEN, theme::TITLE),
        theme::selected(),
    ));
    let tabs = Node {
        flex_direction: layout.pick(FlexDirection::Column, FlexDirection::Row),
        align_items: layout.pick(AlignItems::Start, AlignItems::Center),
        row_gap: px(8.0),
        column_gap: px(8.0),
        ..place(layout.pick(TABS, PHONE_TABS))
    };
    c.spawn((tabs, crate::look::shrink::Shrink, Pickable::IGNORE))
        .with_children(|c| {
            // The switch only if there are two routes.
            if s.has_route(false) && s.has_route(true) {
                for (bot, label) in [(false, Challenge::You), (true, Challenge::MirrorBot)] {
                    let go = Target::Screen(Go::Route(Route::Of(bot)));
                    button(c, &s.say(label), go, theme::BODY);
                }
            }
            if route.legs.len() > 1 {
                for (i, leg) in route.legs.iter().enumerate() {
                    let biome = s.content.biome(leg.biome);
                    let name = biome.map_or_else(String::new, |b| {
                        s.content.biome_name(s.lang(), b).to_owned()
                    });
                    let go = Target::Screen(Go::Route(Route::Biome(i)));
                    button(c, &name, go, theme::BODY);
                }
            }
        });
    map_of(c, f, icons, (&leg.map, &leg.path));
    let lines = s.stop_lines();
    let size = layout.pick(theme::BODY, theme::NOTE);
    c.spawn(panel::padded(layout.pick(STOP, PHONE_STOP)))
        .with_children(|c| {
            if compact {
                c.spawn(text(lines.join("  ·  "), size, theme::TEXT));
            } else {
                for line in lines {
                    c.spawn(text(line, size, theme::TEXT));
                }
            }
        });
    let replay = Go::Route(Route::Replay);
    let main = f.can(replay).then(|| {
        let label = if route.bot {
            Challenge::WatchFight
        } else {
            Challenge::PlayAgain
        };
        (s.say(label), Target::Screen(replay))
    });
    frame::action_bar(c, f, icons, Target::Screen(Go::Nav(NavGo::Back)), main);
}

/// The leg's map, whole on the screen.
fn map_of(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, (map, path): (&Map, &[NodeRef])) {
    let layout = f.layout;
    let drawn = Drawn {
        map,
        path,
        at: None,
        go: |node| Go::Route(Route::Stop(node)),
        // A phone's first and last floor keep room for their names.
        area: layout.pick(route_area(layout), inside(route_area(layout), 50.0)),
        live: false,
    };
    nodes::draw(c, f, icons, &drawn);
}

/// `area` without `by` at its left and right.
fn inside(area: Rect, by: f32) -> Rect {
    let by = Vec2::new(by, 0.0);
    Rect::from_corners(area.min + by, area.max - by)
}
