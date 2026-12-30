//! The buttons that stay at hand during a whole run (journal, deck, sound, help, options, report), behind one run-menu
//! button top right: of the map and the stops here, of the enemy bar in a fight (`fight::hud`). The panel is its
//! own entity over everything; a click beside it closes it (`state/click.rs`).

use crate::input::Clickable;
use crate::layout;
use crate::layout::run_menu::PANEL;
use crate::look::button::{Role, with_icon};
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::theme;
use crate::look::z;
use crate::target::{Go, OverGo, Target};
use crate::{Playing, Step, changed, place};
use bevy::prelude::*;
use presenter::Destination;

#[derive(Component)]
struct Panel;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, show.run_if(changed).in_set(Step::Draw));
}

fn show(
    fight: Res<Playing>,
    icons: Res<Icons>,
    mut commands: Commands,
    old: Query<Entity, With<Panel>>,
) {
    for e in &old {
        commands.entity(e).despawn();
    }
    if !fight.run_menu_over() {
        return;
    }
    // Behind the panel: any other click closes it.
    commands.spawn((
        Panel,
        place(Rect::from_corners(Vec2::ZERO, layout::TABLE.screen)),
        Clickable(Target::Screen(Go::Over(OverGo::RunMenu))),
        GlobalZIndex(z::TOOLS_SHADE),
    ));
    commands
        .spawn((
            Panel,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(10.0),
                padding: px(14.0).all(),
                // As tall as its buttons.
                flex_wrap: FlexWrap::NoWrap,
                height: Val::Auto,
                ..panel::node(PANEL)
            },
            BackgroundColor(theme::PANEL),
            BorderColor::all(theme::PANEL_EDGE),
            GlobalZIndex(z::TOOLS),
        ))
        .with_children(|c| {
            for (place, label, target) in fight.run_menu_items() {
                let role = match place {
                    Destination::Abandon => Role::Danger,
                    _ => Role::Secondary,
                };
                let look = (role, theme::BODY);
                // A list: the icons under each other.
                with_icon(c, &icons, (place.icon(), &label), target, look)
                    .entry::<Node>()
                    .and_modify(|mut n| n.justify_content = JustifyContent::FlexStart);
            }
        });
}
