//! The ConfirmDialog over the screen: Abandon asks first. A dimmed screen, the box in the middle, Cancel
//! (left, focused first) and the action (danger role). A click beside the box is Cancel.

use crate::input::Clickable;
use crate::layout::confirm_dialog::Answer;
use crate::layout::sizes;
use crate::look::button::{Role, button_node};
use crate::look::theme::{self, text};
use crate::look::z;
use crate::target::{Go, OverGo, Target};
use crate::{Playing, Step, changed, place};
use bevy::prelude::*;
use presenter::text::{Menu, Route};

#[derive(Component)]
struct Dialog;

/// The action's button, painted with the danger fill.
#[derive(Component)]
pub struct Danger;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, show.run_if(changed).in_set(Step::Draw));
}

fn show(fight: Res<Playing>, mut commands: Commands, old: Query<Entity, With<Dialog>>) {
    for e in &old {
        commands.entity(e).despawn();
    }
    let Some(d) = fight.confirm_dialog() else {
        return;
    };
    let l = fight.layout;
    let say = |t: Route| fight.session.say(t);
    // Behind the box: dims the screen, and a click on it cancels.
    commands.spawn((
        Dialog,
        place(Rect::from_corners(Vec2::ZERO, l.screen())),
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        Clickable(Target::Screen(Go::Over(OverGo::AbandonNo))),
        GlobalZIndex(z::CONFIRM_SHADE),
    ));
    commands
        .spawn((
            Dialog,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(sizes::SPACE_L),
                padding: px(sizes::SPACE_L).all(),
                border: px(theme::EDGE).all(),
                border_radius: BorderRadius::all(px(theme::RADIUS_PANEL)),
                ..place(crate::layout::confirm_dialog::area(l))
            },
            BackgroundColor(theme::PANEL),
            BorderColor::all(theme::PANEL_EDGE),
            GlobalZIndex(z::CONFIRM),
        ))
        .with_children(|c| {
            c.spawn(text(say(Route::AbandonTitle), theme::TITLE, theme::TEXT));
            c.spawn(text(say(Route::AbandonBody), theme::BODY, theme::MUTED));
        });
    for (answer, go, label) in [
        (
            Answer::Cancel,
            Go::Over(OverGo::AbandonNo),
            fight.session.say(Menu::Cancel),
        ),
        (
            Answer::Action,
            Go::Over(OverGo::AbandonYes),
            say(Route::Abandon),
        ),
    ] {
        let rect = crate::layout::confirm_dialog::button(l, answer);
        let role = d.role(answer);
        commands
            .spawn((
                Dialog,
                Node {
                    justify_content: JustifyContent::Center,
                    ..place(rect)
                },
                GlobalZIndex(z::CONFIRM_BUTTONS),
            ))
            .with_children(|c| {
                let mut b = c.spawn(button_node(Target::Screen(go)));
                if role == Role::Danger {
                    b.insert(Danger);
                }
                b.with_child(text(label, theme::BODY, role.text()));
            });
    }
}
