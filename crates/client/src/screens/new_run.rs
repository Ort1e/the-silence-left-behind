//! Class and seed of a new run.

use super::frame;
use super::setup::{choice, label, row};
use crate::layout::new_run::{CHOICES, PHONE_CHOICES};
use crate::look::button::button_node;
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::theme::{self, text};
use crate::state::Fight;
use crate::target::{Go, NavGo, SetupGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::{ClassSeedView, NewRunView};

/// Taller with the digits under the seed.
const DIGITS: f32 = 60.0;

pub(super) fn class_row(c: &mut ChildSpawnerCommands, v: &ClassSeedView) {
    label(c, v.class_label.clone());
    row(c, |c| {
        for (i, name) in &v.classes {
            choice(c, name, Go::Setup(SetupGo::Class(*i)));
        }
    });
}

pub(super) fn seed_row(c: &mut ChildSpawnerCommands, f: &Fight, v: &ClassSeedView) {
    label(c, v.seed_label.clone());
    row(c, |c| {
        let color = if v.bad_seed {
            theme::error()
        } else {
            theme::GLOW
        };
        c.spawn(text(format!("{}_", v.seed), theme::TITLE, color));
        choice(c, &v.random, Go::Setup(SetupGo::RandomSeed));
    });
    if f.digit_pad() {
        digits(c, f, &v.erase);
    }
}

/// The seed without a keyboard: a button a digit, and one that erases.
fn digits(c: &mut ChildSpawnerCommands, f: &Fight, erase: &str) {
    let size = f.layout.pick(theme::BODY, theme::TITLE);
    let width = f.layout.pick(54.0, 80.0);
    row(c, |c| {
        for d in 0..10 {
            digit(
                c,
                &d.to_string(),
                Go::Setup(SetupGo::SeedDigit(d)),
                (width, size),
            );
        }
        digit(c, erase, Go::Setup(SetupGo::SeedErase), (width * 2.0, size));
    });
}

fn digit(c: &mut ChildSpawnerCommands, label: &str, go: Go, (width, size): (f32, f32)) {
    let mut key = c.spawn(button_node(Target::Screen(go)));
    key.entry::<Node>()
        .and_modify(move |mut n| n.min_width = px(width));
    key.with_child(text(label, size, theme::TEXT));
}

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    frame::base(c, f);
    let layout = f.layout;
    let v = NewRunView::of(&f.session);
    let rows = ClassSeedView::of(&f.session);
    frame::title(c, f, v.title);
    let mut choices = layout.pick(CHOICES, PHONE_CHOICES);
    if f.digit_pad() && !layout.compact() {
        choices.max.y += DIGITS;
    }
    c.spawn(panel::padded(choices)).with_children(|c| {
        class_row(c, &rows);
        seed_row(c, f, &rows);
        if let Some(warning) = v.replaces {
            c.spawn((
                text(warning, theme::BODY, theme::error()),
                Node {
                    margin: UiRect::top(px(16.0)),
                    ..default()
                },
            ));
        }
    });
    let start = f.keyless(v.start);
    let main = Some((start, Target::Screen(Go::Setup(SetupGo::StartRun))));
    frame::action_bar(c, f, icons, Target::Screen(Go::Nav(NavGo::Back)), main);
}
