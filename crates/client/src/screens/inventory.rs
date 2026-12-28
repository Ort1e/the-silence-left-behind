//! The inventory: the deck, and the powers to equip. They stay equipped from fight to fight.

use super::frame;
use crate::input::Clickable;
use crate::look::button::button;
use crate::look::hit_box;
use crate::look::icons::Icons;
use crate::look::theme::{self, text};
use crate::state::Fight;
use crate::target::{Go, NavGo, SetupGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::{InventoryPower, InventoryView};

const WIDTH: f32 = 760.0;
const PHONE_WIDTH: f32 = 360.0;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    let Some(v) = InventoryView::of(&f.session) else {
        return;
    };
    frame::base(c, f);
    frame::column(c, f).with_children(|c| {
        c.spawn(text(
            v.title,
            f.layout.pick(theme::SCREEN, theme::HEADING),
            theme::selected(),
        ));
        c.spawn(text(v.equip, theme::BODY, theme::MUTED));
        let each = |c: &mut ChildSpawnerCommands| {
            for (i, p) in v.powers.iter().enumerate() {
                let width = f.layout.pick(WIDTH, PHONE_WIDTH);
                power(c, (i, width), p);
            }
        };
        // A phone has them in rows.
        if f.layout.compact() {
            let rows = Node {
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: px(8.0),
                row_gap: px(8.0),
                align_self: AlignSelf::Stretch,
                ..default()
            };
            c.spawn((rows, Pickable::IGNORE)).with_children(each);
        } else {
            each(c);
        }
    });
    frame::run_bar(c, f, icons);
    let done = f.keyless(v.done);
    let main = Some((done, Target::Screen(Go::Setup(SetupGo::StartFight))));
    frame::action_bar(c, f, icons, Target::Screen(Go::Nav(NavGo::Back)), main);
}

/// The whole box is clickable; its start mark is a button below, not inside: a click would reach both.
fn power(c: &mut ChildSpawnerCommands, (i, width): (usize, f32), p: &InventoryPower) {
    let column = Node {
        width: px(width),
        flex_direction: FlexDirection::Column,
        row_gap: px(4.0),
        ..default()
    };
    c.spawn((column, Pickable::IGNORE)).with_children(|c| {
        power_box(c, i, p);
        if let Some((words, _)) = &p.start {
            let go = Go::Setup(SetupGo::StartPower(i));
            button(c, words, Target::Screen(go), theme::BODY_S);
        }
    });
}

fn power_box(c: &mut ChildSpawnerCommands, i: usize, p: &InventoryPower) {
    c.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(6.0),
            padding: px(14.0).all(),
            border: px(3.0).all(),
            border_radius: BorderRadius::all(px(12.0)),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_EDGE),
        hit_box::Edge(theme::PANEL_EDGE),
        Clickable(Target::Screen(Go::Setup(SetupGo::Power(i)))),
    ))
    .with_children(|c| {
        c.spawn(text(p.name.clone(), theme::TITLE, theme::TEXT));
        c.spawn(text(p.text.clone(), theme::BODY_S, theme::TEXT));
    });
}
