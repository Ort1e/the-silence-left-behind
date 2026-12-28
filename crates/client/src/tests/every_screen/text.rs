//! No text cut, none over another: what the eye sees of the laid out texts.

use super::super::pad::fit::{in_hand, rect};
use crate::input::scroll::{Scrollable, Thumb};
use crate::look::card::CardTile;
use bevy::prelude::*;
use bevy::text::TextLayoutInfo;
use bevy::ui::UiGlobalTransform;

/// What a text may stick out or cross by (design pixels): rounding.
const SLACK: f32 = 1.5;

/// A glyph's picture has a margin around it.
const SPILL: f32 = 4.0;

/// A box lower than this may not cut a text, even with a scroll bar: a line or two would show.
const MIN_SCROLL: f32 = 120.0;

/// A text on screen: what it says, its rect, the layer it is drawn in.
struct Shown {
    entity: Entity,
    name: String,
    at: Rect,
    layer: i32,
    /// What is left of `at` once its boxes have clipped it.
    seen: Rect,
}

/// The entity and its ancestors.
fn up(w: &World, e: Entity) -> impl Iterator<Item = Entity> {
    std::iter::successors(Some(e), |&e| w.get::<ChildOf>(e).map(ChildOf::parent))
}

fn boxed(w: &World, e: Entity) -> Option<Rect> {
    Some(rect(w.get(e)?, w.get::<UiGlobalTransform>(e)?))
}

fn ink(w: &World, e: Entity) -> Option<Rect> {
    let (n, g) = (w.get::<ComputedNode>(e)?, w.get::<UiGlobalTransform>(e)?);
    let r = crate::look::shrink::ink(n, g, w.get::<TextLayoutInfo>(e)?)?;
    let k = n.inverse_scale_factor();
    Some(Rect::from_corners(r.min * k, r.max * k))
}

/// Does the box have a scroll bar of its own?
fn scrolls(w: &World, e: Entity, thumbs: &[Entity]) -> bool {
    w.get::<Scrollable>(e).is_some() && thumbs.contains(&e)
}

/// The texts on screen, out of the cards, whose faces clip by design.
fn shown(app: &mut App) -> Vec<Shown> {
    let w = app.world_mut();
    let mut q = w.query::<(Entity, &Text, &InheritedVisibility)>();
    let seen: Vec<Entity> = q
        .iter(w)
        .filter(|(_, _, v)| v.get())
        .map(|(e, _, _)| e)
        .collect();
    let texts: Vec<(Entity, String)> = seen
        .into_iter()
        .map(|e| (e, crate::tests::kit::whole(w, e)))
        .filter(|(_, said)| !said.is_empty())
        .map(|(e, said)| (e, said.chars().take(30).collect()))
        .collect();
    texts
        .into_iter()
        .filter_map(|(e, name)| {
            if in_hand(w, e) || up(w, e).any(|a| w.get::<CardTile>(a).is_some()) {
                return None;
            }
            let at = ink(w, e)?;
            let layer = up(w, e)
                .find_map(|a| w.get::<GlobalZIndex>(a))
                .map_or(0, |z| z.0);
            let mut seen = at;
            for a in up(w, e).skip(1) {
                let clips = w
                    .get::<Node>(a)
                    .is_some_and(|n| n.overflow != Overflow::visible());
                if let Some(room) = boxed(w, a).filter(|_| clips) {
                    seen = seen.intersect(room);
                }
            }
            Some(Shown {
                entity: e,
                name,
                at,
                layer,
                seen,
            })
        })
        .collect()
}

/// Texts that a box cuts, or that are larger than their own node. Only a high enough box with a scroll
/// bar may hold more than it shows.
pub(super) fn cut(app: &mut App) -> Vec<String> {
    let texts = shown(app);
    let w = app.world_mut();
    let mut q = w.query::<&Thumb>();
    let thumbs: Vec<Entity> = q.iter(w).map(|t| t.0).collect();
    let mut out = Vec::new();
    for t in &texts {
        if let Some(node) = boxed(w, t.entity)
            && (t.at.width() > node.width() + SPILL || t.at.height() > node.height() + SPILL)
        {
            out.push(format!(
                "{:?} {:?} spills out of its node {node:?}",
                t.name, t.at
            ));
        }
        for a in up(w, t.entity).skip(1) {
            let Some(overflow) = w.get::<Node>(a).map(|n| n.overflow) else {
                continue;
            };
            let Some(room) = boxed(w, a) else { continue };
            if overflow == Overflow::visible() {
                continue;
            }
            let past = t.at.min.x < room.min.x - SLACK
                || t.at.max.x > room.max.x + SLACK
                || t.at.min.y < room.min.y - SLACK
                || t.at.max.y > room.max.y + SLACK;
            if past {
                if scrolls(w, a, &thumbs) && room.height() >= MIN_SCROLL {
                    break;
                }
                out.push(format!(
                    "{:?} {:?} is cut by its box {room:?}",
                    t.name, t.at
                ));
                break;
            }
        }
    }
    out
}

/// Two texts of the same layer over one another.
pub(super) fn crossing(app: &mut App) -> Vec<String> {
    let texts = shown(app);
    let mut out = Vec::new();
    for (i, a) in texts.iter().enumerate() {
        for b in &texts[i + 1..] {
            let both = a.seen.intersect(b.seen);
            if a.layer == b.layer && both.width() > SLACK && both.height() > SLACK {
                out.push(format!(
                    "{:?} {:?} is over {:?} {:?}",
                    a.name, a.seen, b.name, b.seen
                ));
            }
        }
    }
    out
}

/// Check: no text of a box that shrinks its words was shrunk to the smallest size (the box needs more
/// room at this text size), and none still spills out of its box.
///
/// Not on the phone: its floor (11 CSS px, `theme::text_floor`) is what the words are asked to keep, so a
/// text that reaches it is the rule working; the fit checks still fail a text that spills at it.
pub(super) fn floor(app: &mut App) -> Vec<String> {
    if app.world().resource::<crate::Playing>().layout.compact() {
        return Vec::new();
    }
    let texts = shown(app);
    let w = app.world();
    texts
        .iter()
        .filter(|t| crate::look::shrink::at_floor(w, t.entity))
        .map(|t| format!("{:?} was shrunk to the smallest size {:?}", t.name, t.at))
        .collect()
}

#[test]
fn shrinking_text_is_fitted_in_the_same_frame() {
    let c = super::test_content();
    let mut app = super::opened(c, (844, 390), duel_core::Lang::En);
    let e = {
        let w = app.world_mut();
        let mut q = w.query::<(Entity, &Text)>();
        let candidates: Vec<Entity> = q
            .iter(w)
            .filter(|(_, text)| !text.0.is_empty())
            .map(|(e, _)| e)
            .collect();
        candidates
            .into_iter()
            .find(|&e| {
                up(w, e).any(|a| w.get::<crate::look::shrink::Shrink>(a).is_some())
                    && crate::look::shrink::requested(w, e).is_some()
            })
            .expect("a text that has already shrunk")
    };
    let requested = {
        let w = app.world();
        match crate::look::shrink::requested(w, e).expect("requested size") {
            FontSize::Px(size) => size,
            other => panic!("the probe needs a pixel font size, got {other:?}"),
        }
    };
    app.world_mut().get_mut::<Text>(e).expect("text").0 =
        "a long wordy label that needs to shrink before it is shown ".repeat(8);

    app.update();
    let first = {
        let w = app.world();
        let FontSize::Px(size) = w.get::<TextFont>(e).expect("font").font_size else {
            panic!("the probe needs a pixel font size")
        };
        assert!(
            w.get::<TextColor>(e).expect("color").0.to_srgba().alpha > 0.0,
            "the fitted text was hidden"
        );
        assert!(
            size < requested,
            "text {e:?} did not shrink: requested {requested}, got {size}"
        );
        size
    };

    app.update();
    let second = {
        let w = app.world();
        let FontSize::Px(size) = w.get::<TextFont>(e).expect("font").font_size else {
            panic!("the probe needs a pixel font size")
        };
        size
    };
    assert_eq!(
        first.to_bits(),
        second.to_bits(),
        "text {e:?} was still shrinking after its first displayed frame: {first} then {second}"
    );
}
