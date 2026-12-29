//! Where each card is drawn: on its way to its place, raised under the pointer, or following it.

use crate::Playing;
use crate::fight::sync::{Area, Home, Slot, Staged};
use crate::input::{DragOffset, Hover};
use crate::layout;
use crate::look::z;
use crate::motion::effects::Acts;
use bevy::ecs::query::QueryData;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

const HOVER_RISE: f32 = 46.0;
/// Seconds to a new place.
const MOVE: f32 = 0.30;
/// The same, for what the pointer does.
const HOVER: f32 = 0.10;

/// A place on screen: a center, a tilt, and a scale of the node's size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub center: Vec2,
    pub angle: f32,
    pub scale: f32,
}

impl Pose {
    pub fn between(a: Pose, b: Pose, k: f32) -> Pose {
        Pose {
            center: a.center.lerp(b.center, k),
            angle: a.angle + (b.angle - a.angle) * k,
            scale: a.scale + (b.scale - a.scale) * k,
        }
    }
}

/// Fast, then slower.
pub fn ease(k: f32) -> f32 {
    1.0 - (1.0 - k.clamp(0.0, 1.0)).powi(3)
}

/// A card on its way. `size`: the node's, which changes with the place.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Motion {
    pub now: Pose,
    from: Pose,
    to: Pose,
    size: Vec2,
    t: f32,
    secs: f32,
}

impl Motion {
    /// Just there: it goes home from `from`.
    pub fn new(from: Rect, size: Vec2, angle: f32) -> Motion {
        let pose = Pose {
            center: from.center(),
            angle,
            scale: from.height() / size.y,
        };
        Motion {
            now: pose,
            from: pose,
            to: pose,
            size,
            t: 1.0,
            secs: 1.0,
        }
    }

    fn resize(&mut self, size: Vec2) {
        if self.size != size {
            let k = self.size.y / size.y;
            // The same size on screen, until it grows or shrinks.
            for p in [&mut self.now, &mut self.from, &mut self.to] {
                p.scale *= k;
            }
            self.size = size;
        }
    }

    fn go(&mut self, to: Pose, secs: f32, dt: f32) {
        if self.to != to {
            (self.from, self.to) = (self.now, to);
            (self.t, self.secs) = (0.0, secs);
        }
        self.t += dt;
        let k = self.t / self.secs;
        self.now = if k >= 1.0 {
            to
        } else {
            Pose::between(self.from, to, ease(k))
        };
    }

    fn jump(&mut self, to: Pose) {
        (self.now, self.from, self.to, self.t) = (to, to, to, self.secs);
    }

    pub fn moving(&self) -> bool {
        self.now != self.to
    }
}

/// Puts a node of this size in a pose.
pub fn put(node: &mut Mut<Node>, transform: &mut Mut<UiTransform>, p: Pose, size: Vec2) {
    let min = p.center - size / 2.0;
    let (left, top) = (px(min.x), px(min.y));
    if node.left != left || node.top != top {
        (node.left, node.top) = (left, top);
    }
    let (rotation, scale) = (Rot2::radians(p.angle), Vec2::splat(p.scale));
    if transform.rotation != rotation || transform.scale != scale {
        (transform.rotation, transform.scale) = (rotation, scale);
    }
}

/// A card on screen: where it belongs, how it moves there, and what places it.
#[derive(QueryData)]
#[query_data(mutable)]
pub struct MovingCard {
    slot: &'static Slot,
    home: &'static Home,
    staged: Option<&'static Staged>,
    motion: &'static mut Motion,
    node: &'static mut Node,
    transform: &'static mut UiTransform,
    z: &'static mut GlobalZIndex,
    pickable: &'static mut Pickable,
}

/// What the pointer does to the cards.
#[derive(SystemParam)]
pub struct Pointing<'w> {
    hover: Res<'w, Hover>,
    offset: Res<'w, DragOffset>,
}

pub fn arrange(
    time: Res<Time>,
    fight: Res<Playing>,
    pointing: Pointing,
    acts: Res<Acts>,
    mut cards: Query<MovingCard>,
) {
    let Pointing { hover, offset } = pointing;
    let dragging = fight.picking.dragging();
    let base = HOVER_RISE;
    let bottom = layout::TABLE.screen.y;
    for mut card in &mut cards {
        let (slot, home, staged) = (card.slot, card.home, card.staged);
        let motion = &mut card.motion;
        // A monster that attacks stays in its zone, an arrow leaves it.
        let dragged = dragging == Some(slot.target) && slot.area != Area::Field;
        // A held tray card stays down when not pointed: it would hide the tray's title.
        let pointed = hover.0 == Some(slot.target);
        let raised = match slot.area {
            Area::Hand => pointed || fight.picking.held() == Some(slot.target),
            Area::Shelf => pointed,
            _ => false,
        };
        // A pointed hand card below the screen's edge rises until it is whole; it only grows (instead of
        // moving) by what keeps its bottom edge under the pointer. A held one that is not pointed rises a
        // little only, off the zones it may go to.
        let hidden = (home.rect.max.y - bottom).max(0.0);
        let rise = if hover.0 == Some(slot.target) {
            base.max(hidden)
        } else {
            base
        };
        let grow = (rise - hidden).max(0.0);
        let mut size = home.rect.size();
        motion.resize(size);
        let mut goal = Pose {
            center: home.rect.center(),
            angle: home.angle,
            scale: 1.0,
        };
        if dragged {
            goal.center += offset.0;
            goal.angle = 0.0;
            motion.jump(goal);
        } else {
            let was = (motion.to.center - goal.center).abs();
            if raised {
                goal.center.y -= rise;
                goal.angle = 0.0;
            }
            // From the same place, raised or not.
            let near = was.x < 1.0 && was.y < rise + 1.0;
            motion.go(goal, if near { HOVER } else { MOVE }, time.delta_secs());
        }
        let act = staged.and_then(|s| acts.offset(s.0));
        let attacks = staged.is_some_and(|s| acts.attacks(s.0));
        let level = match (dragged, raised, act.is_some() || moving_far(motion)) {
            (true, ..) => z::CARD_DRAGGED,
            _ if attacks => z::CARD_ATTACKING,
            (_, true, _) => z::CARD_RAISED,
            (.., true) => z::CARD_MOVING,
            _ => home.z,
        };
        let mut pose = motion.now;
        pose.center += act.unwrap_or_default();
        // A raised card grows instead of moving: it would leave a pointer on its bottom edge.
        if raised && !dragged {
            pose.center.y += grow / 2.0;
            size.y += grow;
        }
        if card.node.height != px(size.y) {
            card.node.height = px(size.y);
        }
        put(&mut card.node, &mut card.transform, pose, size);
        card.z.set_if_neq(GlobalZIndex(level));
        // What is under a dragged card receives the drop.
        card.pickable.set_if_neq(Pickable {
            should_block_lower: !dragged,
            is_hoverable: true,
        });
    }
}

/// On its way to another place, not just raised.
fn moving_far(m: &Motion) -> bool {
    m.moving() && m.secs > HOVER
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_motion_ends_where_it_goes() {
        let from = Rect::from_corners(Vec2::ZERO, Vec2::new(100.0, 200.0));
        let mut m = Motion::new(from, Vec2::new(50.0, 100.0), 0.0);
        assert_eq!(m.now.scale, 2.0);
        let to = Pose {
            center: Vec2::new(500.0, 500.0),
            angle: 0.2,
            scale: 1.0,
        };
        let mut left = f32::MAX;
        for _ in 0..10 {
            m.go(to, 0.3, 0.04);
            let now = m.now.center.distance(to.center);
            assert!(now <= left, "never goes back");
            left = now;
        }
        assert!(m.now == to && !m.moving());
        // A new size at the same place looks the same.
        m.resize(Vec2::new(100.0, 200.0));
        assert_eq!(m.now.scale, 0.5);
    }
}
