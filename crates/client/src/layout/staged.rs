//! The stage, drawn on the design screen: it gets its rectangles from here.

use super::{TABLE, Who, Zone};
use crate::layout;
use crate::stage::{self, Spots};
use crate::target::Pile;
use bevy::log::warn;
use bevy::math::{Rect, Vec2};

pub type Stage = stage::Stage<Places>;
pub type Effect = stage::Effect<Places>;
pub type Card = stage::Card<Places>;

/// The screen's own places, as the stage asks for them.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Places;

impl Spots for Places {
    type Rect = Rect;
    type Point = Vec2;

    fn pile_rect(self, p: Pile) -> Rect {
        layout::pile_spot(p)
    }

    fn hand_rect(self, i: usize, n: usize) -> Rect {
        layout::hand(i, n).0
    }

    fn zone_rect(self, who: Who, z: Zone, zones: usize) -> Rect {
        layout::zone(who, z, zones)
    }

    fn played_rect(self, _who: Who) -> Rect {
        layout::preview_card()
    }

    fn outside_rect(self, who: Who) -> Rect {
        layout::outside(who)
    }

    fn life_at(self, who: Who) -> Vec2 {
        layout::life(who)
    }

    fn middle(self) -> Vec2 {
        TABLE.screen / 2.0
    }

    fn center(r: Rect) -> Vec2 {
        r.center()
    }

    fn warn(message: &str) {
        warn!("{message}");
    }
}
