//! What is laid out fits: no button over another, no text past its box or the screen.

use super::walk::spots;
use super::*;
use crate::input::Clickable;
use bevy::ui::UiGlobalTransform;

/// What a box may stick out by (design pixels): rounding.
const SLACK: f32 = 1.5;

/// Where a laid-out box is, in design pixels: the box it paints in (a turned box reads turned), not
/// the box it lays out.
pub(in crate::tests) fn rect(n: &ComputedNode, g: &UiGlobalTransform) -> Rect {
    let k = n.inverse_scale_factor();
    let r = crate::look::shrink::rect(n, g);
    Rect::from_corners(r.min * k, r.max * k)
}

fn outside(inner: Rect, outer: Rect) -> bool {
    inner.min.x < outer.min.x - SLACK
        || inner.min.y < outer.min.y - SLACK
        || inner.max.x > outer.max.x + SLACK
        || inner.max.y > outer.max.y + SLACK
}

/// Part of a card of the hand: the hand stands below the screen's edge, its cards turned.
pub(in crate::tests) fn in_hand(w: &World, mut e: Entity) -> bool {
    loop {
        if w.get::<Clickable>(e)
            .is_some_and(|c| matches!(c.0, Target::Hand(_)))
        {
            return true;
        }
        match w.get::<ChildOf>(e) {
            Some(parent) => e = parent.parent(),
            None => return false,
        }
    }
}

/// Part of a scrolled list that is not in view (it comes with the scroll): its rect leaves the list's.
pub(in crate::tests) fn scrolled_out(w: &World, e: Entity, at: Rect) -> bool {
    let mut up = e;
    while let Some(parent) = w.get::<ChildOf>(up) {
        up = parent.parent();
        if w.get::<crate::input::scroll::Scrollable>(up).is_some()
            && let (Some(n), Some(g)) = (w.get::<ComputedNode>(up), w.get::<UiGlobalTransform>(up))
        {
            return outside(at, rect(n, g));
        }
    }
    false
}

/// Texts that leave their box or the screen (the layout's design screen).
pub(in crate::tests) fn texts(app: &mut App) -> Vec<String> {
    let mut out = Vec::new();
    let screen = Rect::from_corners(Vec2::ZERO, crate::layout::TABLE.screen);
    let w = app.world_mut();
    let mut q = w.query::<(
        Entity,
        &Text,
        &ComputedNode,
        &UiGlobalTransform,
        Option<&ChildOf>,
    )>();
    // A box that clips shows only what fits (a card's name panel): what passes it isn't drawn.
    let mut boxes = w.query::<(&ComputedNode, &UiGlobalTransform, &Node)>();
    let texts: Vec<(String, Rect, Option<Entity>)> = q
        .iter(w)
        .filter(|(e, t, n, g, _)| {
            !t.0.is_empty()
                && n.size().y > 0.0
                && !in_hand(w, *e)
                && !scrolled_out(w, *e, rect(n, g))
        })
        .map(|(e, _, n, g, p)| {
            let said = crate::tests::kit::whole(w, e);
            (said, rect(n, g), p.map(ChildOf::parent))
        })
        .collect();
    for (text, at, parent) in texts {
        let name: String = text.chars().take(30).collect();
        if outside(at, screen) {
            out.push(format!("{name:?} leaves the screen: {at:?}"));
        }
        let held = parent.and_then(|p| boxes.get(w, p).ok());
        let held = held.filter(|(.., node)| node.overflow == Overflow::visible());
        if let Some((n, g, _)) = held {
            let room = rect(n, g);
            if outside(at, room) && room.height() > 0.0 {
                out.push(format!("{name:?} {at:?} overflows its box {room:?}"));
            }
        }
    }
    out
}

/// Buttons over one another, where they can be clicked. The cards of the hand fan out over one
/// another.
pub(in crate::tests) fn covers(app: &mut App) -> Vec<String> {
    let mut out = Vec::new();
    let all = spots(app);
    let w = app.world();
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            if scrolled_out(w, a.entity, a.rect) || scrolled_out(w, b.entity, b.rect) {
                continue;
            }
            let both = a.rect.intersect(b.rect);
            let fanned = matches!((a.target, b.target), (Target::Hand(_), Target::Hand(_)));
            if both.width() > SLACK && both.height() > SLACK && !fanned {
                out.push(format!(
                    "{:?} {:?} covers {:?} {:?}",
                    a.target, a.rect, b.target, b.rect
                ));
            }
        }
    }
    out
}
