//! The run's relics under the power: a chip per relic (one for all on a phone), read in the preview
//! panel like a card. They are passive, a click does nothing.

use crate::Playing;
use crate::fight::hud::CardText;
use crate::input::Clickable;
use crate::layout::Layout;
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
pub(crate) struct RelicRow;

pub(crate) fn spawn_row(c: &mut ChildSpawnerCommands) {
    c.spawn((
        RelicRow,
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

/// What the chips were built for: the row, the layout, the relic ids and the language.
type Shown = (Entity, Layout, Vec<String>, presenter::Lang);

/// Rebuilt when the relics, the layout or the language change.
pub(crate) fn chips(
    fight: Res<Playing>,
    mut commands: Commands,
    rows: Query<Entity, With<RelicRow>>,
    mut shown: Local<Option<Shown>>,
) {
    let Ok(row) = rows.single() else { return };
    let ids: Vec<String> = relics(&fight).iter().map(|r| r.id.clone()).collect();
    let now = (row, fight.layout, ids, fight.session.lang());
    if shown.as_ref() == Some(&now) {
        return;
    }
    let voice = fight.session.voice();
    let labels: Vec<(String, Target)> = match fight.layout {
        _ if now.2.is_empty() => Vec::new(),
        Layout::Wide => relics(&fight)
            .iter()
            .enumerate()
            .map(|(i, r)| (voice.relic(r), Target::Relic(i)))
            .collect(),
        _ => {
            let n = now.2.len();
            vec![(fight.session.say(Hud::RelicsCount { n }), Target::Relics)]
        }
    };
    commands
        .entity(row)
        .despawn_related::<Children>()
        .with_children(|c| {
            for (label, target) in labels {
                chip(c, label, target);
            }
        });
    *shown = Some(now);
}

fn chip(c: &mut ChildSpawnerCommands, label: String, target: Target) {
    c.spawn((
        Node {
            padding: UiRect::axes(px(10.0), px(4.0)),
            border: px(2.0).all(),
            border_radius: BorderRadius::all(px(8.0)),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_EDGE),
        Clickable(target),
    ))
    .with_child(text(label, theme::NOTE, theme::TEXT));
}

/// A relic in the preview panel: its name and its text, as on the chest.
pub(crate) fn preview_text(f: &Fight, t: Target) -> Option<CardText> {
    let voice = f.session.voice();
    let found = relics(f);
    match t {
        Target::Relic(i) => {
            let r = found.get(i)?;
            Some(CardText {
                stats: None,
                effects: Vec::new(),
                name: voice.relic(r),
                kind: f.session.say(Collection::Relic),
                body: view::relic_text(voice, r),
                flavor: None,
                rarity: None,
                enemy: false,
            })
        }
        Target::Relics => {
            let each = found.iter().map(|r| {
                f.session.say(Hud::RelicLine {
                    name: voice.relic(r),
                    text: view::relic_text(voice, r),
                })
            });
            Some(CardText {
                stats: None,
                effects: Vec::new(),
                name: f.session.say(Hud::RelicsCount { n: found.len() }),
                kind: String::new(),
                body: each.collect::<Vec<_>>().join("\n\n"),
                flavor: None,
                rarity: None,
                enemy: false,
            })
        }
        _ => None,
    }
}
