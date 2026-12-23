//! The stage, drawn with this layout: it gets its rectangles from here.

use super::{Layout, Who, Zone};
use crate::stage::{self, Spots};
use crate::target::Pile;
use bevy::log::warn;
use bevy::math::{Rect, Vec2};

pub type Stage = stage::Stage<Layout>;
pub type Effect = stage::Effect<Layout>;
pub type Card = stage::Card<Layout>;

impl Spots for Layout {
    type Rect = Rect;
    type Point = Vec2;

    fn pile_rect(self, p: Pile) -> Rect {
        self.pile_spot(p)
    }

    fn hand_rect(self, i: usize, n: usize) -> Rect {
        self.hand(i, n).0
    }

    fn zone_rect(self, who: Who, z: Zone, zones: usize) -> Rect {
        self.zone(who, z, zones)
    }

    fn played_rect(self, who: Who) -> Rect {
        self.played(who, 0)
    }

    fn outside_rect(self, who: Who) -> Rect {
        self.outside(who)
    }

    fn life_at(self, who: Who) -> Vec2 {
        self.life(who)
    }

    fn middle(self) -> Vec2 {
        self.screen() / 2.0
    }

    fn center(r: Rect) -> Vec2 {
        r.center()
    }

    fn warn(message: &str) {
        warn!("{message}");
    }
}
