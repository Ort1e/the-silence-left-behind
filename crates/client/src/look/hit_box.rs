//! The clickable box: a part that is not a button (a card, a tab, a map node, a list row). It has a resting
//! edge color; `border` is the one rule for the edge of every clickable thing, buttons and piles too.

use crate::Playing;
use crate::input::{Clickable, Hover};
use crate::look::theme;
use crate::target::Target;
use bevy::prelude::*;

/// A clickable thing that isn't a `button::Button`, with its edge color when nothing happens.
#[derive(Component)]
pub struct Edge(pub Color);

/// The edge color of a clickable thing: the chosen one stands out, then the one pointed at; `lit` is a
/// color that says "use this" (a glow); otherwise its resting color.
pub fn border(rest: Color, pointed: bool, chosen: bool, lit: Option<Color>) -> Color {
    if chosen {
        theme::selected()
    } else if pointed {
        theme::TEXT
    } else {
        lit.unwrap_or(rest)
    }
}

/// The edges of the clickable boxes that lead to a screen.
pub fn edges(
    fight: Res<Playing>,
    hover: Res<Hover>,
    mut q: Query<(&Edge, &Clickable, &mut BorderColor)>,
) {
    for (edge, c, mut b) in &mut q {
        let Target::Screen(go) = c.0 else { continue };
        let pointed = fight.can(go) && hover.0 == Some(c.0);
        let color = border(edge.0, pointed, fight.chosen(go), None);
        b.set_if_neq(BorderColor::all(color));
    }
}
