//! Who sets out on a new run, and its seed.

use super::frame;
use super::setup::{choice, label, row};
use super::travelers;
use crate::layout::new_run::{CARDS, SEED};
use crate::look::button::button_node;
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::theme::{self, centered, text};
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

/// The seed and its buttons. A phone has one line for them, keys included, and no room for the label.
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
        row(c, |c| digits(c, &v.erase));
    }
}

/// The seed without a keyboard: a button a digit, and one that erases.
fn digits(c: &mut ChildSpawnerCommands, erase: &str) {
    let size = theme::BODY;
    let width = 54.0;
    for d in 0..10 {
        digit(
            c,
            &d.to_string(),
            Go::Setup(SetupGo::SeedDigit(d)),
            (width, size),
        );
    }
    digit(c, erase, Go::Setup(SetupGo::SeedErase), (width * 1.7, size));
}

fn digit(c: &mut ChildSpawnerCommands, label: &str, go: Go, (width, size): (f32, f32)) {
    let mut key = c.spawn(button_node(Target::Screen(go)));
    key.entry::<Node>()
        .and_modify(move |mut n| n.min_width = px(width));
    key.with_child(text(label, size, theme::TEXT));
}

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    frame::base(c);
    let v = NewRunView::of(&f.session);
    let rows = ClassSeedView::of(&f.session);
    frame::title(c, v.title);
    travelers::cards(c, icons, CARDS, &v.travelers);
    let mut seed = SEED;
    if f.digit_pad() {
        seed.max.y += DIGITS;
    }
    let warning = |words: String| centered(words, theme::BODY_S, theme::error());
    c.spawn(panel::padded(seed)).with_children(|c| {
        if let Some(levels) = &v.levels {
            row(c, |c| {
                label(c, levels.label.clone());
                for n in 0..=levels.open {
                    choice(c, &n.to_string(), Go::Setup(SetupGo::Level(n)));
                }
            });
        }
        seed_row(c, f, &rows);
        if let Some(words) = &v.replaces {
            c.spawn(warning(words.clone()));
        }
    });
    let start = v.start;
    let main = Some((start, Target::Screen(Go::Setup(SetupGo::StartRun))));
    frame::action_bar(c, f, icons, Target::Screen(Go::Nav(NavGo::Back)), main);
}
