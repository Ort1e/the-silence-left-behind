//! The buttons that stay at hand during a whole run (journal, deck, sound, help, options, report), behind one run-menu
//! button top right: of the map and the stops here, of the enemy bar in a fight (`fight::hud`). The panel is its
//! own entity over everything; a click beside it closes it (`state/click.rs`).

use crate::input::Clickable;
use crate::layout::run_menu::{PANEL, PHONE_PANEL};
use crate::look::button::button;
use crate::look::theme;
use crate::look::z;
use crate::target::{Go, OverGo, Target};
use crate::{Playing, Step, changed, place};
use bevy::prelude::*;

// The same on a phone.

#[derive(Component)]
struct Panel;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, show.run_if(changed).in_set(Step::Draw));
}

fn show(fight: Res<Playing>, mut commands: Commands, old: Query<Entity, With<Panel>>) {
    for e in &old {
        commands.entity(e).despawn();
    }
    if !fight.run_menu_over() {
        return;
    }
    // Behind the panel: any other click closes it.
    commands.spawn((
        Panel,
        place(Rect::from_corners(Vec2::ZERO, fight.layout.screen())),
        Clickable(Target::Screen(Go::Over(OverGo::RunMenu))),
        GlobalZIndex(z::TOOLS_SHADE),
    ));
    commands
        .spawn((
            Panel,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(fight.layout.pick(10.0, 6.0)),
                padding: px(fight.layout.pick(14.0, 10.0)).all(),
                border: px(theme::EDGE).all(),
                border_radius: BorderRadius::all(px(theme::RADIUS_PANEL)),
                // As tall as its buttons; a phone's wraps into columns.
                flex_wrap: fight.layout.pick(FlexWrap::NoWrap, FlexWrap::Wrap),
                height: fight.layout.pick(Val::Auto, px(PHONE_PANEL.height())),
                ..place(fight.layout.pick(PANEL, PHONE_PANEL))
            },
            BackgroundColor(theme::PANEL),
            BorderColor::all(theme::PANEL_EDGE),
            GlobalZIndex(z::TOOLS),
        ))
        .with_children(|c| {
            for (label, target) in fight.run_menu_items() {
                button(c, &label, target, theme::BODY);
            }
        });
}
