//! A box of fixed room (a bar, a column of buttons) whose words would leave it at a larger text size, or
//! with a long name: its texts get smaller until they fit, rather than lie over their neighbours. Long
//! reading text scrolls instead (`input/scroll.rs`).

use crate::input::scroll::Scrollable;
use crate::look::button::Button;
use crate::look::card::CardTile;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::text::TextLayoutInfo;
use bevy::ui::{UiGlobalTransform, UiSystems};

/// Nothing may leave this box: its texts shrink so that they don't.
#[derive(Component, Default)]
pub struct Shrink;

/// The size a shrunk text was asked for.
#[derive(Component)]
struct Asked(FontSize);

/// A refit changed a font and the UI must be laid out again before rendering.
#[derive(Resource, Default)]
struct RefitNeeded(bool);

/// One step smaller.
const STEP: f32 = 0.92;
/// No text gets smaller than this (design pixels); the phone's floor is higher.
const SMALLEST: f32 = 11.0;
/// The smallest size in this layout.
fn smallest(layout: crate::layout::Layout) -> f32 {
    if layout.compact() {
        SMALLEST.max(super::theme::PHONE_FLOOR)
    } else {
        SMALLEST
    }
}
/// A glyph's picture has a margin around it (physical pixels).
const INK: f32 = 3.0;
/// What may stick out by rounding (physical pixels).
const SLACK: f32 = 1.0;
/// A safety bound; the 11 px floor normally ends the loop much sooner.
const MAX_REFIT: usize = 128;

pub fn plugin(app: &mut App) {
    app.init_resource::<RefitNeeded>()
        // Restoring words must reach Bevy's change detection before it measures them.
        .add_systems(
            PostUpdate,
            restore
                .before(bevy::text::detect_text_needs_rerender)
                .before(UiSystems::Content),
        )
        .add_systems(PostUpdate, shrink.after(UiSystems::PostLayout))
        // Rerun the existing schedule, not a copy of its systems: their change trackers already
        // know which node additions and removals were handled. Rendering happens after `Last`.
        .add_systems(Last, refit);
}

/// Finish every shrink in this frame, rather than showing one step and waiting for the next frame.
fn refit(world: &mut World) {
    for _ in 0..MAX_REFIT {
        if !world.resource::<RefitNeeded>().0 {
            break;
        }
        world.run_schedule(PostUpdate);
    }
}

/// Has this text been shrunk all the way to the smallest size? Tests only: a box that does that has
/// too little room for its words at this text size.
#[cfg(test)]
pub(crate) fn at_floor(w: &World, e: Entity) -> bool {
    w.get::<Asked>(e).is_some()
        && matches!(w.get::<TextFont>(e), Some(f) if f.font_size == FontSize::Px(smallest(w.resource::<crate::Playing>().layout)))
}

/// The size requested before shrinking, for the same-frame regression test.
#[cfg(test)]
pub(crate) fn requested(w: &World, e: Entity) -> Option<FontSize> {
    w.get::<Asked>(e).map(|asked| asked.0)
}

/// New words in a box: its texts try their own sizes again.
fn restore(
    mut commands: Commands,
    boxes: Query<Entity, With<Shrink>>,
    children: Query<&Children>,
    changed: Query<(), Changed<Text>>,
    mut texts: Query<(&mut TextFont, &Asked)>,
) {
    for b in &boxes {
        if !children.iter_descendants(b).any(|e| changed.contains(e)) {
            continue;
        }
        for e in children.iter_descendants(b) {
            if let Ok((mut font, asked)) = texts.get_mut(e) {
                font.font_size = asked.0;
                commands.entity(e).remove::<Asked>();
            }
        }
    }
}

type Laid = (
    &'static ComputedNode,
    &'static UiGlobalTransform,
    &'static InheritedVisibility,
);

/// Where a text's glyphs are, in the same units as `rect` (physical pixels): its node may be larger or
/// smaller than what is written. Bevy lays the text out at the window's scale factor, so `glyph.position`
/// and the atlas rect are already physical: they add to the physical corner without any conversion.
pub fn ink(n: &ComputedNode, g: &UiGlobalTransform, laid: &TextLayoutInfo) -> Option<Rect> {
    let corner = g.translation - n.size() / 2.0 + n.content_inset().min_inset;
    laid.glyphs
        .iter()
        .map(|glyph| {
            let size = glyph.atlas_info.rect.size();
            Rect::from_center_size(corner + glyph.position, size)
        })
        .reduce(|a, b| a.union(b))
}

/// The node's rect in physical pixels.
pub(crate) fn rect(n: &ComputedNode, g: &UiGlobalTransform) -> Rect {
    Rect::from_center_size(g.translation, n.size())
}

/// What the box holds that is out of it, or a text out of its own parent: words and buttons only, not a
/// card's (its face clips) nor a scrolled list's.
fn spills(w: &Held, b: Entity, room: Rect) -> bool {
    let Ok(held) = w.children.get(b) else {
        return false;
    };
    held.iter().any(|e| {
        if w.apart.contains(e) {
            return false;
        }
        let Ok((n, g, seen)) = w.nodes.get(e) else {
            return false;
        };
        let at = rect(n, g);
        let ink = w.laid.get(e).ok().and_then(|l| ink(n, g, l));
        let counts = w.words.contains(e) && seen.get() && !at.is_empty();
        let out = |room: Rect| room.union(at) != room;
        let parent = w
            .parents
            .get(e)
            .ok()
            .and_then(|p| w.nodes.get(p.parent()).ok());
        let past_parent = parent
            .is_some_and(|(n, g, _)| out(rect(n, g).inflate(SLACK / n.inverse_scale_factor())));
        let past_node =
            ink.is_some_and(|i| rect(n, g).inflate(INK).union(i) != rect(n, g).inflate(INK));
        (counts && (out(room) || past_parent || past_node)) || spills(w, e, room)
    })
}

type Words = Or<(With<Text>, With<Button>)>;
/// A card's face clips by design, a scrolled list shows part of itself.
type Apart = Or<(With<CardTile>, With<Scrollable>)>;
type Shrinking = (With<Shrink>, Without<Scrollable>);

/// The boxes' insides, as laid out.
#[derive(SystemParam)]
struct Held<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    parents: Query<'w, 's, &'static ChildOf>,
    nodes: Query<'w, 's, Laid>,
    laid: Query<'w, 's, &'static TextLayoutInfo>,
    words: Query<'w, 's, (), Words>,
    apart: Query<'w, 's, (), Apart>,
}

/// What a refit writes.
#[derive(SystemParam)]
struct Fonts<'w, 's> {
    commands: Commands<'w, 's>,
    needed: ResMut<'w, RefitNeeded>,
    texts: Query<'w, 's, (&'static mut TextFont, Option<&'static Asked>)>,
}

fn shrink(
    fight: Res<crate::Playing>,
    boxes: Query<(Entity, &ComputedNode, &UiGlobalTransform), Shrinking>,
    held: Held,
    mut fonts: Fonts,
) {
    fonts.needed.0 = false;
    for (b, n, g) in &boxes {
        let room = rect(n, g).inflate(SLACK / n.inverse_scale_factor());
        if room.is_empty() || !spills(&held, b, room) {
            continue;
        }
        for e in held.children.iter_descendants(b) {
            let Ok((mut font, asked)) = fonts.texts.get_mut(e) else {
                continue;
            };
            let FontSize::Px(size) = font.font_size else {
                continue;
            };
            let smaller = (size * STEP).max(smallest(fight.layout));
            if smaller < size {
                if asked.is_none() {
                    fonts.commands.entity(e).insert(Asked(font.font_size));
                }
                font.font_size = FontSize::Px(smaller);
                fonts.needed.0 = true;
            }
        }
    }
}
