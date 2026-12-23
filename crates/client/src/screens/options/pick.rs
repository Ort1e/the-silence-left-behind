//! The choice list of an options setting (`OptionPick`): a panel over the options screen, the current
//! value marked as chosen. A click beside the panel closes it; picking a value applies it and closes it
//! too (`option_action`). The keys do the same (`state/click.rs`).

use crate::input::Clickable;
use crate::look::button::button;
use crate::look::theme::{self, text};
use crate::look::z;
use crate::target::{Go, OptionGo, OptionPick, OverGo, Target};
use crate::{Playing, Step, changed, place};
use bevy::prelude::*;
use presenter::text::Options;
use presenter::{AnalyticsConsent, Session, Speed, TextSize};

#[derive(Component)]
struct PickList;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, show.run_if(changed).in_set(Step::Draw));
}

fn show(fight: Res<Playing>, mut commands: Commands, old: Query<Entity, With<PickList>>) {
    for e in &old {
        commands.entity(e).despawn();
    }
    let Some(p) = fight.options_pick() else {
        return;
    };
    if fight.session.screen != presenter::Screen::Options {
        return;
    }
    let l = fight.layout;
    let s = &fight.session;
    // Behind the panel: a click beside it closes the list.
    commands.spawn((
        PickList,
        place(Rect::from_corners(Vec2::ZERO, l.screen())),
        Clickable(Target::Screen(Go::Over(OverGo::OptionsPick(p)))),
        GlobalZIndex(z::DROPDOWN_SHADE),
    ));
    commands
        .spawn((
            PickList,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(8.0),
                padding: px(14.0).all(),
                border: px(theme::EDGE).all(),
                border_radius: BorderRadius::all(px(theme::RADIUS_PANEL)),
                ..place(crate::layout::confirm_dialog::area(l))
            },
            BackgroundColor(theme::PANEL),
            BorderColor::all(theme::PANEL_EDGE),
            GlobalZIndex(z::DROPDOWN),
        ))
        .with_children(|c| {
            c.spawn(text(pick_title(p, s), theme::LABEL, theme::MUTED));
            for (word, go) in choices(p, s) {
                button(c, &word, Target::Screen(go), theme::BODY);
            }
        });
}

/// The name of the setting, over its list.
fn pick_title(p: OptionPick, s: &Session) -> String {
    let say = |o: Options| s.say(o);
    match p {
        OptionPick::Motion => say(Options::Motion),
        OptionPick::Speed => say(Options::EnemySpeed),
        OptionPick::Window => say(Options::Window),
        OptionPick::TextSize => say(Options::TextSize),
        OptionPick::Palette => say(Options::Palette),
        OptionPick::Mirror => say(Options::MirrorBot),
        OptionPick::Analytics => say(Options::Analytics),
    }
}

/// The words and the setting of each entry of a choice list.
fn choices(p: OptionPick, s: &Session) -> Vec<(String, Go)> {
    let say = |o: Options| s.say(o);
    match p {
        OptionPick::Motion => vec![
            (
                say(Options::MotionFull),
                Go::Set(OptionGo::ReducedMotion(false)),
            ),
            (
                say(Options::MotionReduced),
                Go::Set(OptionGo::ReducedMotion(true)),
            ),
        ],
        OptionPick::Speed => Speed::ALL
            .iter()
            .map(|v| (say(Options::speed(*v)), Go::Set(OptionGo::Speed(*v))))
            .collect(),
        OptionPick::Window => vec![
            (say(Options::Windowed), Go::Set(OptionGo::Fullscreen(false))),
            (
                say(Options::Fullscreen),
                Go::Set(OptionGo::Fullscreen(true)),
            ),
        ],
        OptionPick::TextSize => TextSize::ALL
            .iter()
            .map(|v| (say(Options::text_size(*v)), Go::Set(OptionGo::TextSize(*v))))
            .collect(),
        OptionPick::Palette => vec![
            (
                say(Options::PaletteStandard),
                Go::Set(OptionGo::Colorblind(false)),
            ),
            (
                say(Options::PaletteColorblind),
                Go::Set(OptionGo::Colorblind(true)),
            ),
        ],
        OptionPick::Mirror => vec![
            (
                say(Options::MirrorHidden),
                Go::Set(OptionGo::ShowMirror(false)),
            ),
            (
                say(Options::MirrorShown),
                Go::Set(OptionGo::ShowMirror(true)),
            ),
        ],
        OptionPick::Analytics => vec![
            (
                say(Options::AnalyticsOff),
                Go::Set(OptionGo::Analytics(AnalyticsConsent::Declined)),
            ),
            (
                say(Options::AnalyticsOn),
                Go::Set(OptionGo::Analytics(AnalyticsConsent::Accepted)),
            ),
        ],
    }
}
