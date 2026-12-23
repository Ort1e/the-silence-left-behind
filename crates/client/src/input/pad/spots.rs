//! What the focus can be on: every clickable thing a mouse could hit now. As picking does, from the
//! front: what is covered by a screen, a panel or another card isn't there.

use crate::input::Clickable;
use crate::layout::Layout;
use crate::target::Target;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::{CalculatedClip, UiGlobalTransform, UiStack};

/// A clickable thing on screen, in design pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    pub entity: Entity,
    pub target: Target,
    pub rect: Rect,
    /// Where the D-pad sees it: `rect`, but a hand card's resting place, so that the hand stays one row
    /// at the bottom while its focused card rises.
    pub nav: Rect,
}

/// A box over more of the screen than this closes something when clicked beside it: B does that.
const BACKDROP: f32 = 0.5;

/// Where a box is tried, from its center, in its own size: a card under its neighbour shows a side.
const TRIED: [Vec2; 9] = [
    Vec2::new(0.0, 0.0),
    Vec2::new(-0.4, 0.0),
    Vec2::new(0.4, 0.0),
    Vec2::new(0.0, -0.4),
    Vec2::new(0.0, 0.4),
    Vec2::new(-0.4, -0.4),
    Vec2::new(0.4, -0.4),
    Vec2::new(-0.4, 0.4),
    Vec2::new(0.4, 0.4),
];

type Parts = (
    &'static ComputedNode,
    &'static UiGlobalTransform,
    Option<&'static Pickable>,
    Option<&'static InheritedVisibility>,
    Option<&'static CalculatedClip>,
);

#[derive(SystemParam)]
pub struct Spots<'w, 's> {
    stack: Option<Res<'w, UiStack>>,
    nodes: Query<'w, 's, Parts>,
    clickables: Query<'w, 's, (Entity, &'static Clickable)>,
    parents: Query<'w, 's, &'static ChildOf>,
}

impl Spots<'_, '_> {
    /// The first clickable thing from `e` up, as a click bubbles.
    fn up(&self, e: Entity) -> Option<(Entity, Target)> {
        let mut up = std::iter::once(e).chain(self.parents.iter_ancestors(e));
        up.find_map(|e| self.clickables.get(e).ok())
            .map(|(e, c)| (e, c.0))
    }

    pub fn target_of(&self, e: Entity) -> Option<Target> {
        self.up(e).map(|(_, t)| t)
    }

    /// Would a click at this point (physical pixels) reach `wanted`?
    fn hits(&self, stack: &UiStack, at: Vec2, wanted: Entity) -> bool {
        for &e in stack.uinodes.iter().rev() {
            let Ok((node, transform, pickable, visible, clip)) = self.nodes.get(e) else {
                continue;
            };
            let here = node.size() != Vec2::ZERO
                && visible.is_some_and(|v| v.get())
                && node.contains_point(*transform, at)
                && clip.is_none_or(|c| c.contains_point(at));
            if !here {
                continue;
            }
            let hoverable = pickable.is_none_or(|p| p.is_hoverable);
            if hoverable && self.up(e).is_some_and(|(found, _)| found == wanted) {
                return true;
            }
            if pickable.is_none_or(|p| p.should_block_lower) {
                return false;
            }
        }
        false
    }

    pub fn all(&self, layout: Layout) -> Vec<Spot> {
        let Some(stack) = &self.stack else {
            return vec![];
        };
        let screen = layout.screen();
        let in_hand = self.clickables.iter();
        let in_hand = in_hand
            .filter(|(_, c)| matches!(c.0, Target::Hand(_)))
            .count();
        let mut out = Vec::new();
        for (entity, click) in &self.clickables {
            // The zones' rows take drops only: their cards are clicked.
            if matches!(click.0, Target::Row(..)) {
                continue;
            }
            let Ok((node, transform, ..)) = self.nodes.get(entity) else {
                continue;
            };
            let size = node.size();
            if size.x <= 0.0 || size.y <= 0.0 {
                continue;
            }
            // Its corners on screen: a card of the hand is turned a little.
            let corner = |k: Vec2| transform.transform_point2(size * k);
            let corners = [TRIED[5], TRIED[6], TRIED[7], TRIED[8]].map(|k| corner(k * 1.25));
            let mut rect = Rect::from_corners(corners[0], corners[1]);
            rect = rect.union_point(corners[2]).union_point(corners[3]);
            // From physical pixels to the design's.
            let k = node.inverse_scale_factor();
            let rect = Rect::from_corners(rect.min * k, rect.max * k);
            if rect.width() * rect.height() > BACKDROP * screen.x * screen.y {
                continue;
            }
            // Only where it is on screen: the hand stands below the edge, where nothing covers it.
            let shown = Rect::from_corners(Vec2::ZERO, screen);
            let tried =
                |t: Vec2| shown.contains(corner(t) * k) && self.hits(stack, corner(t), entity);
            if TRIED.iter().any(|&t| tried(t)) {
                let nav = match click.0 {
                    Target::Hand(i) => layout.hand(i, in_hand).0,
                    _ => rect,
                };
                out.push(Spot {
                    entity,
                    target: click.0,
                    rect,
                    nav,
                });
            }
        }
        // The same order every frame: ties are broken the same way.
        out.sort_by_key(|s| s.entity);
        out
    }
}
