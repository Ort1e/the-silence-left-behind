//! A single fight set up by hand (dev builds, in English): class, seed, enemy, cards and powers. The class and seed
//! rows are those of a new run.

use super::new_run::{class_row, seed_row};
use super::{detail_box, frame};
use crate::layout::setup::FIGHT;
use crate::look::button::button;
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::theme::{self, text};
use crate::state::Fight;
use crate::target::{Go, NavGo, SetupGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::{About, ClassSeedView, SingleFightView, power_about};

/// A line of buttons that wraps.
pub(super) fn row(c: &mut ChildSpawnerCommands, fill: impl FnOnce(&mut ChildSpawnerCommands)) {
    c.spawn((
        Node {
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            column_gap: px(8.0),
            row_gap: px(6.0),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(fill);
}

pub(super) fn label(c: &mut ChildSpawnerCommands, s: impl Into<String>) {
    c.spawn(text(s, theme::LABEL, theme::MUTED));
}

pub(super) fn choice(c: &mut ChildSpawnerCommands, s: &str, go: Go) {
    button(c, s, Target::Screen(go), theme::BODY_S);
}

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    frame::base(c, f);
    let v = SingleFightView::of(&f.session);
    let rows = ClassSeedView::of(&f.session);
    frame::title(c, f, "Single fight".to_owned());
    detail_box(c, f.layout);
    c.spawn(panel::padded(FIGHT)).with_children(|c| {
        class_row(c, &rows);
        seed_row(c, f, &rows);
        label(c, "Enemy");
        row(c, |c| {
            for (i, [name, ..]) in v.enemies.iter().enumerate() {
                choice(c, name, Go::Setup(SetupGo::Enemy(i)));
            }
        });
        let max = v.max_powers;
        label(c, format!("Powers: 1 to {max} ({} picked)", f.powers_on()));
        row(c, |c| {
            for (i, [name, ..]) in v.powers.iter().enumerate() {
                choice(c, name, Go::Setup(SetupGo::Power(i)));
            }
        });
        if f.powers_on() > 1 {
            label(c, "Starts on");
            row(c, |c| {
                for (i, [name, ..]) in v.powers.iter().enumerate() {
                    if f.session.power_choices().get(i).is_some_and(|p| p.on) {
                        choice(c, name, Go::Setup(SetupGo::StartPower(i)));
                    }
                }
            });
        }
        label(c, "Reward cards added to the starter (a run earns them)");
        row(c, |c| {
            for (i, [name, ..]) in v.cards.iter().enumerate() {
                choice(c, name, Go::Setup(SetupGo::AddCard(i)));
            }
        });
    });
    let start = Some((
        "Start the fight (Enter)".to_owned(),
        Target::Screen(Go::Setup(SetupGo::StartFight)),
    ));
    frame::action_bar(c, f, icons, Target::Screen(Go::Nav(NavGo::Back)), start);
}

pub fn about(f: &Fight, go: Go) -> Option<About> {
    let v = SingleFightView::of(&f.session);
    let (mut list, i) = match go {
        // The inventory's powers too.
        Go::Setup(SetupGo::Power(i)) => return power_about(&f.session, i),
        Go::Setup(SetupGo::Enemy(i)) => (v.enemies, i),
        Go::Setup(SetupGo::AddCard(i)) => (v.cards, i),
        _ => return None,
    };
    (i < list.len()).then(|| list.swap_remove(i))
}
