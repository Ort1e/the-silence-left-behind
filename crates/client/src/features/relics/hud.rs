//! What acts in the fight without being played: the run's relics and pieces of gear under the power, a chip each,
//! and the enemy's piece under its life. Read in the preview panel like a card; passive, a click does nothing.

use crate::Playing;
use crate::fight::hud::CardText;
use crate::input::Clickable;
use crate::look::theme::{self, text};
use crate::state::Fight;
use crate::target::Target;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::RelicDef;
use presenter::text::{Collection, Hud};
use presenter::view;

/// Where the chips go, empty in a single fight.
#[derive(Component)]
pub(crate) struct RelicRow(presenter::Who);

pub(crate) fn spawn_row(c: &mut ChildSpawnerCommands, who: presenter::Who) {
    c.spawn((
        RelicRow(who),
        Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(6.0),
            row_gap: px(6.0),
            ..default()
        },
        Pickable::IGNORE,
    ));
}

/// The relics of the run in progress, in the order they were found.
pub(crate) fn relics(f: &Fight) -> Vec<&RelicDef> {
    let Some(run) = &f.session.flow.run() else {
        return Vec::new();
    };
    let content = &f.session.content;
    let found = run.relics.iter();
    found
        .filter_map(|id| content.relic(&run.archetype, id))
        .collect()
}

/// What `who` has that acts in the fight now; out of a fight, the run's relics.
fn held(f: &Fight, who: presenter::Who) -> Vec<&RelicDef> {
    let mut held = all_held(f, who);
    // A set's two steps go by its name: one chip.
    held.dedup_by(|a, b| a.id == b.id);
    held
}

fn all_held(f: &Fight, who: presenter::Who) -> Vec<&RelicDef> {
    match f.session.bout.game() {
        Some(g) if who == presenter::Who::Player => g.relics().iter().collect(),
        Some(g) => g.enemy_relics().iter().collect(),
        None if who == presenter::Who::Player => relics(f),
        None => Vec::new(),
    }
}

/// All `r` does for `who`: a set's steps are told together.
fn whole_text(f: &Fight, who: presenter::Who, r: &RelicDef) -> String {
    let voice = f.session.voice();
    let same = all_held(f, who).into_iter().filter(|x| x.id == r.id);
    let each = same.map(|x| view::relic_text(voice, x));
    each.collect::<Vec<_>>().join(" ")
}

/// Both sides', yours first: what `Target::Relic` counts in.
fn shown_in_fight(f: &Fight) -> Vec<&RelicDef> {
    let mut all = held(f, presenter::Who::Player);
    all.extend(held(f, presenter::Who::Enemy));
    all
}

/// What the chips were built for: the rows, the ids of each side and the language.
type Shown = (Vec<Entity>, [Vec<String>; 2], presenter::Lang);

/// Rebuilt when the relics or the language change.
pub(crate) fn chips(
    fight: Res<Playing>,
    mut commands: Commands,
    rows: Query<(Entity, &RelicRow)>,
    mut shown: Local<Option<Shown>>,
) {
    let sides = [presenter::Who::Player, presenter::Who::Enemy];
    let ids = sides.map(|who| held(&fight, who).iter().map(|r| r.id.clone()).collect());
    let mut there: Vec<Entity> = rows.iter().map(|(e, _)| e).collect();
    there.sort_unstable();
    let now: Shown = (there, ids, fight.session.lang());
    if shown.as_ref() == Some(&now) {
        return;
    }
    let voice = fight.session.voice();
    let yours = held(&fight, presenter::Who::Player).len();
    for (row, &RelicRow(who)) in &rows {
        let found = held(&fight, who);
        let first = if who == presenter::Who::Player {
            0
        } else {
            yours
        };
        let labels: Vec<(String, Target)> = found
            .iter()
            .enumerate()
            .map(|(i, r)| (voice.relic(r), Target::Relic(first + i)))
            .collect();
        let edge = match who {
            presenter::Who::Player => theme::PANEL_EDGE,
            presenter::Who::Enemy => theme::ENEMY,
        };
        commands
            .entity(row)
            .despawn_related::<Children>()
            .with_children(|c| {
                for (label, target) in labels {
                    chip(c, label, target, (edge, who));
                }
            });
    }
    *shown = Some(now);
}

/// The enemy's sits on its name's line, so it is no taller than the name.
fn chip(
    c: &mut ChildSpawnerCommands,
    label: String,
    target: Target,
    (edge, who): (Color, presenter::Who),
) {
    let (down, edged, size) = match who {
        presenter::Who::Player => (4.0, 2.0, theme::NOTE),
        presenter::Who::Enemy => (0.0, 1.0, theme::TINY),
    };
    c.spawn((
        Node {
            padding: UiRect::axes(px(10.0), px(down)),
            border: px(edged).all(),
            border_radius: BorderRadius::all(px(8.0)),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(edge),
        Clickable(target),
    ))
    .with_child(text(label, size, theme::TEXT));
}

/// A relic or a piece in the preview panel: its name and its text, as on the chest.
pub(crate) fn preview_text(f: &Fight, t: Target) -> Option<CardText> {
    let voice = f.session.voice();
    let told = |name: String, kind: String, body: String| CardText {
        stats: None,
        effects: Vec::new(),
        name,
        kind,
        body,
        flavor: None,
        face: None,
        enemy: false,
    };
    match t {
        Target::Relic(i) => {
            let found = shown_in_fight(f);
            let r = found.get(i)?;
            let content = &f.session.content;
            let set = content.gear_sets.iter().any(|s| s.id == r.id);
            let kind = if set || content.piece(&r.id).is_some() {
                f.session.say(Hud::GearPiece)
            } else {
                f.session.say(Collection::Relic)
            };
            let enemy = i >= held(f, presenter::Who::Player).len();
            let who = if enemy {
                presenter::Who::Enemy
            } else {
                presenter::Who::Player
            };
            let mut shown = told(voice.relic(r), kind, whole_text(f, who, r));
            shown.enemy = enemy;
            Some(shown)
        }
        _ => None,
    }
}
