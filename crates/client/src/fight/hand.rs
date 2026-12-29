//! The hand: a fan at the bottom.

use crate::fight::sync::{Area, Home, Want};
use crate::layout;
use crate::state::Fight;
use crate::target::Target;

pub fn wanted(f: &Fight) -> Vec<Want> {
    let hand = &f.playback.stage().player.hand;
    let n = hand.len();
    let card = |(i, c)| {
        let (rect, angle) = layout::hand(i, n);
        let home = Home {
            rect,
            angle,
            z: 10 + i as i32,
        };
        Want::staged(f, Area::Hand, Target::Hand(i), c, home)
    };
    hand.iter().enumerate().map(card).collect()
}
