//! A rules text with its keywords marked: pointing at one (or tapping it) tells what it means, in a small box by
//! the pointer. Where the words are found: `duel_core::describe::segments`.

use crate::input::PointerAt;
use crate::layout;
use crate::look::{theme, z};
use crate::{Playing, Step};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::picking::events::{PointerOut, PointerOver};
use bevy::prelude::*;
use presenter::Voice;
use presenter::view::{Keyword, keyword_text, segments};

/// The width of the box that tells a term, in design pixels.
const WIDTH: f32 = 360.0;
/// The box's distance from the pointer.
const APART: f32 = 18.0;

/// A keyword's word in a text.
#[derive(Component, Debug, Clone, Copy)]
pub struct Term(pub Keyword);

/// The term pointed at, if one is.
#[derive(Resource, Default, Debug)]
pub struct Told(Option<(Entity, Keyword)>);

impl Told {
    pub fn pointing(&self) -> bool {
        self.0.is_some()
    }
}

/// The box that tells the term.
#[derive(Component)]
struct Tip;

pub fn plugin(app: &mut App) {
    app.init_resource::<Told>()
        .add_observer(over)
        .add_observer(out)
        .add_systems(Update, tell.in_set(Step::Draw));
}

/// Draws `s` with its terms marked. `enemy`: an enemy card's text.
pub fn rules<'a>(
    c: &'a mut ChildSpawnerCommands,
    voice: Voice,
    s: &str,
    enemy: bool,
    (size, color): (f32, Color),
) -> EntityCommands<'a> {
    let mut parts = segments(voice.language(), s, enemy);
    // The first plain words are the text's own; the rest are spans of it.
    let first = match parts.first() {
        Some(p) if p.term.is_none() => parts.remove(0).text,
        _ => "",
    };
    let mut root = c.spawn(theme::text(first, size, color));
    root.with_children(|c| {
        for p in parts {
            let color = TextColor(match p.term {
                Some(_) => theme::GLOW,
                None => color,
            });
            let span = (TextSpan::new(p.text), theme::font(size), color);
            match p.term {
                Some(k) => c.spawn((span, Term(k))),
                None => c.spawn((span, Pickable::IGNORE)),
            };
        }
    });
    root
}

/// The definitions of the terms `texts` say, a line each: for who can't point at a word.
pub fn listed(c: &mut ChildSpawnerCommands, voice: Voice, texts: &[&str], enemy: bool) {
    let l = voice.language();
    let mut found: Vec<Keyword> = Vec::new();
    for s in texts {
        found.extend(segments(l, s, enemy).into_iter().filter_map(|p| p.term));
    }
    for k in Keyword::ALL.into_iter().filter(|k| found.contains(k)) {
        c.spawn(theme::text(definition(voice, k), theme::NOTE, theme::MUTED));
    }
}

fn definition(voice: Voice, k: Keyword) -> String {
    let said = keyword_text(voice.language(), k);
    said.trim_matches(['(', ')']).to_owned()
}

fn over(e: On<PointerOver>, q: Query<&Term>, mut told: ResMut<Told>) {
    if let Ok(t) = q.get(e.event_target()) {
        told.0 = Some((e.event_target(), t.0));
    }
}

fn out(e: On<PointerOut>, mut told: ResMut<Told>) {
    if told.0.is_some_and(|(at, _)| at == e.event_target()) {
        told.0 = None;
    }
}

fn tell(
    mut told: ResMut<Told>,
    (terms, boxes): (Query<(), With<Term>>, Query<Entity, With<Tip>>),
    (pointer, fight): (Res<PointerAt>, Res<Playing>),
    mut commands: Commands,
    mut shown: Local<Option<(Entity, Keyword)>>,
) {
    // Its text was drawn again: nothing is left to point at.
    if told.0.is_some_and(|(at, _)| !terms.contains(at)) {
        told.0 = None;
    }
    if *shown == told.0 {
        return;
    }
    *shown = told.0;
    for e in &boxes {
        commands.entity(e).despawn();
    }
    let Some((_, k)) = told.0 else { return };
    let screen = layout::TABLE.screen;
    let at = pointer.0.unwrap_or(screen / 2.0);
    // Toward the middle of the screen, so it stays on it.
    let mut node = Node {
        position_type: PositionType::Absolute,
        width: px(WIDTH),
        border: px(theme::EDGE).all(),
        border_radius: BorderRadius::all(px(theme::RADIUS_BOX)),
        padding: UiRect::all(px(10.0)),
        ..default()
    };
    if at.x < screen.x / 2.0 {
        node.left = px(at.x + APART);
    } else {
        node.right = px(screen.x - at.x + APART);
    }
    if at.y < screen.y / 2.0 {
        node.top = px(at.y + APART);
    } else {
        node.bottom = px(screen.y - at.y + APART);
    }
    let text = definition(fight.session.voice(), k);
    commands
        .spawn((
            Tip,
            node,
            BackgroundColor(theme::PANEL),
            BorderColor::all(theme::GLOW),
            GlobalZIndex(z::TERM),
            Pickable::IGNORE,
        ))
        .with_child(theme::text(text, theme::BODY, theme::TEXT));
}
