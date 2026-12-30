//! The options: sound, enemy speed, window, Mirror Bot, language. Opened from the menu, or over a fight or the map,
//! where it is the pause. Every change is saved at once (`presenter::Session::settings`). One line per setting:
//! its name, then its control — a choice list (`pick.rs`) for the settings chosen among several values.

use super::setup::{choice, label};
use super::{column, frame};
use crate::input::Clickable;
use crate::input::scroll::{self, Memory, Scrollable};
use crate::layout::options::CHOICES;
use crate::look::button::{Role, with_icon};
use crate::look::icons::Icons;
use crate::look::theme::{self, text};
use crate::look::{hit_box, panel};
use crate::state::{Fight, has_fullscreen};
use crate::target::{Go, NavGo, OptionGo, OptionPick, OverGo, Target};
use crate::{Playing, Step, changed};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};
use presenter::text::{Menu, Options, Report, Route};
use presenter::{AnalyticsConsent, Destination, Settings};

mod pick;
#[cfg(target_arch = "wasm32")]
pub mod web;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, window_mode.run_if(changed).in_set(Step::Draw));
    pick::plugin(app);
    #[cfg(target_arch = "wasm32")]
    app.add_systems(Update, web::follow.in_set(Step::Draw));
}

/// The window follows the setting (in a browser, `web::follow` asks the page).
fn window_mode(fight: Res<Playing>, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    if cfg!(target_arch = "wasm32") || !has_fullscreen() {
        return;
    }
    let wanted = if fight.session.settings().fullscreen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    };
    for mut w in &mut windows {
        if w.mode != wanted {
            w.mode = wanted;
        }
    }
}

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, at: &Memory) {
    frame::base(c);
    let s = &f.session;
    let say = |o: Options| s.say(o);
    let paused = s.paused();
    let title = if paused {
        Options::Paused
    } else {
        Options::Title
    };
    frame::title(c, say(title));
    if paused {
        paused_hint(c, f);
    }
    let choices = CHOICES;
    let area = Rect::new(
        choices.min.x,
        choices.min.y,
        choices.max.x - scroll::BAR - scroll::GAP,
        choices.max.y,
    );
    let top = if at.0 == scroll::OPTIONS { at.1 } else { 0.0 };
    let mut list = c.spawn((
        panel::scrolling(area),
        ScrollPosition(Vec2::new(0.0, top)),
        Scrollable,
    ));
    let list_id = list.id();
    list.with_children(|c| {
        sound_settings(c, f);
        play_settings(c, f);
        if !paused && s.can_reset() {
            reset(c, f, icons);
        }
    });
    scroll::bar(c, area, list_id);
    bars(c, f, icons);
}

fn paused_hint(c: &mut ChildSpawnerCommands, f: &Fight) {
    let hint = Rect::new(160.0, 160.0, 1760.0, 200.0);
    let words = f.session.say(Options::PausedHint);
    c.spawn(column(hint))
        .with_child(text(words, theme::BODY, theme::MUTED));
}

/// One setting on one line: its name, then its control on the right.
fn line(
    c: &mut ChildSpawnerCommands,
    name: String,
    control: impl FnOnce(&mut ChildSpawnerCommands),
) {
    c.spawn((
        Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            column_gap: px(12.0),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        label(c, name);
        // Never wraps: a volume row is one line, and a wrapping row broke it by a rounded pixel.
        let one_line = Node {
            align_items: AlignItems::Center,
            column_gap: px(8.0),
            ..default()
        };
        c.spawn((one_line, Pickable::IGNORE)).with_children(control);
    });
}

/// The selector of a setting: its current value; a click opens its choice list.
fn selector(c: &mut ChildSpawnerCommands, word: &str, p: OptionPick) {
    choice(c, word, Go::Over(OverGo::OptionsPick(p)));
}

/// Sound, then language, motion and the controls.
fn sound_settings(c: &mut ChildSpawnerCommands, f: &Fight) {
    let s = &f.session;
    let say = |o: Options| s.say(o);
    line(c, say(Options::Sound), |c| volume(c, f));
    line(c, say(Options::Music), |c| music(c, f));
    line(c, say(Options::Language), |c| {
        choice(c, &s.say(Menu::Language), Go::Set(OptionGo::Language));
    });
    line(c, say(Options::Motion), |c| {
        let word = if s.settings().reduced_motion {
            say(Options::MotionReduced)
        } else {
            say(Options::MotionFull)
        };
        selector(c, &word, OptionPick::Motion);
    });
    line(c, say(Options::Controls), |c| {
        choice(c, &say(Options::ControlsShow), Go::Nav(NavGo::Controls));
    });
}

/// The enemy's speed, then how things look.
fn play_settings(c: &mut ChildSpawnerCommands, f: &Fight) {
    let s = &f.session;
    let say = |o: Options| s.say(o);
    line(c, say(Options::EnemySpeed), |c| {
        selector(
            c,
            &say(Options::speed(s.settings().speed)),
            OptionPick::Speed,
        );
    });
    c.spawn(text(say(Options::SpeedHint), theme::NOTE, theme::MUTED));
    if has_fullscreen() {
        line(c, say(Options::Window), |c| {
            let word = if s.settings().fullscreen {
                say(Options::Fullscreen)
            } else {
                say(Options::Windowed)
            };
            selector(c, &word, OptionPick::Window);
        });
    }
    line(c, say(Options::TextSize), |c| {
        selector(
            c,
            &say(Options::text_size(s.settings().text_size)),
            OptionPick::TextSize,
        );
    });
    line(c, say(Options::Palette), |c| {
        let word = if s.settings().colorblind {
            say(Options::PaletteColorblind)
        } else {
            say(Options::PaletteStandard)
        };
        selector(c, &word, OptionPick::Palette);
    });
    line(c, say(Options::MirrorBot), |c| {
        let word = if s.shows_mirror() {
            say(Options::MirrorShown)
        } else {
            say(Options::MirrorHidden)
        };
        selector(c, &word, OptionPick::Mirror);
    });
    line(c, say(Options::Analytics), |c| {
        let word = match s.settings().analytics {
            AnalyticsConsent::Accepted => say(Options::AnalyticsOn),
            _ => say(Options::AnalyticsOff),
        };
        selector(c, &word, OptionPick::Analytics);
    });
}

/// Erases the progression, once asked again: apart from the settings, and red.
fn reset(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    let label = f.session.say(Menu::ResetProgression);
    let go = Target::Screen(Go::Nav(NavGo::AskReset));
    let look = (Role::Danger, theme::BODY_S);
    with_icon(c, icons, (Destination::Reset.icon(), &label), go, look)
        .entry::<Node>()
        .and_modify(|mut n| {
            n.align_self = AlignSelf::FlexEnd;
            n.margin = UiRect::top(px(24.0));
        });
}

/// Back (Resume, over a fight) and the report.
fn bars(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    let s = &f.session;
    let say = |o: Options| s.say(o);
    let back = if s.paused() {
        say(Options::Resume)
    } else {
        s.say(Route::BackEsc)
    };
    frame::action_bar_as(c, icons, (back, Target::Screen(Go::Nav(NavGo::Back))), None);
    let report = Target::Screen(Go::Over(OverGo::Report));
    frame::end_button(c, icons, (Destination::Report, s.say(Report::Open), report));
}

/// The music's level: one box per step, and the percentage.
fn music(c: &mut ChildSpawnerCommands, f: &Fight) {
    let s = &f.session;
    for v in
        (Settings::VOLUME_STEP..=Settings::VOLUME_MAX).step_by(usize::from(Settings::VOLUME_STEP))
    {
        level_box(c, f, Go::Set(OptionGo::MusicVolume(v)));
    }
    let n = s.settings().music;
    c.spawn((
        text(s.say(Options::Volume { n }), theme::BODY, theme::TEXT),
        Node {
            min_width: px(70.0),
            ..default()
        },
    ));
}

/// One box of a level row: lit up to the level, greyed when muted.
fn level_box(c: &mut ChildSpawnerCommands, f: &Fight, go: Go) {
    let fill = match (f.chosen(go), f.muted()) {
        (true, false) => theme::GLOW,
        (true, true) => theme::MUTED,
        _ => theme::BUTTON,
    };
    let size = crate::layout::options::level();
    c.spawn((
        Node {
            width: px(size.x),
            height: px(size.y),
            border: px(2.0).all(),
            border_radius: BorderRadius::all(px(4.0)),
            ..default()
        },
        BackgroundColor(fill),
        BorderColor::all(theme::PANEL_EDGE),
        hit_box::Edge(theme::PANEL_EDGE),
        Clickable(Target::Screen(go)),
    ));
}

/// One box per step (click one to set the volume there), the percentage, mute.
fn volume(c: &mut ChildSpawnerCommands, f: &Fight) {
    let s = &f.session;
    let step = Settings::VOLUME_STEP;
    for v in (step..=Settings::VOLUME_MAX).step_by(usize::from(step)) {
        level_box(c, f, Go::Set(OptionGo::Volume(v)));
    }
    let n = s.settings().volume;
    c.spawn((
        text(s.say(Options::Volume { n }), theme::BODY, theme::TEXT),
        Node {
            min_width: px(70.0),
            ..default()
        },
    ));
    let mute = if f.muted() {
        Options::Muted
    } else {
        Options::Mute
    };
    choice(c, &s.say(mute), Go::Set(OptionGo::Mute));
}
