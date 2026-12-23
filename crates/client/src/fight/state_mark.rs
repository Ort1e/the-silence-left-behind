//! The state mark: a small ringed chip just outside a card, centred on its side that tells its state by a shape, not
//! by the halo's color alone (`docs/design/ui/accessibility.md`, X-04): a check when chosen, a card
//! being picked when it can be chosen, crossed swords when it can attack, a bolt when it can be
//! played otherwise. Always on.

use crate::fight::sync::{Area, Look, Slot};
use crate::look::icons::Icons;
use crate::look::theme;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Icon;

/// The chip of a card, hidden when the card is in no state.
#[derive(Component, Debug, Clone, Copy)]
pub struct StateMark;

/// What a card's look says by shape, the strongest first.
pub fn mark(look: &Look) -> Option<(Icon, Color)> {
    if look.selected {
        Some((Icon::CheckMark, theme::selected()))
    } else if look.target {
        Some((Icon::CardPick, theme::target()))
    } else if look.attack {
        Some((Icon::CrossedSwords, theme::GLOW))
    } else if look.glow {
        Some((Icon::PowerLightning, theme::GLOW))
    } else {
        None
    }
}

/// Between the card's edge and its mark.
const APART: f32 = 4.0;

/// Whether a card of this area is on the board, so its mark goes beside it.
pub fn beside(area: Area) -> bool {
    matches!(area, Area::Field | Area::Played)
}

/// The chip, spawned hidden outside the card, so it reads as help and not as part of the card: centred
/// on the left of a board card (the zones leave room across), centred above it anywhere else.
/// Its width is a sixth of the card, at least 16 px.
pub fn chip(c: &mut ChildSpawnerCommands, icons: &Icons, size: Vec2, area: Area) {
    let side = (size.x / 6.0).max(16.0);
    let out = px(-side - APART);
    let (top, left) = if beside(area) {
        (px((size.y - side) / 2.0), out)
    } else {
        (out, px((size.x - side) / 2.0))
    };
    c.spawn((
        StateMark,
        Node {
            position_type: PositionType::Absolute,
            top,
            left,
            width: px(side),
            height: px(side),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: px(2.0).all(),
            border_radius: BorderRadius::all(px(side / 2.0)),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::selected()),
        Visibility::Hidden,
        GlobalZIndex(0),
        Pickable::IGNORE,
    ))
    .with_child(icons.node(Icon::CheckMark, side * 0.65, theme::selected()));
}

/// How far above its card a mark is drawn: over the next cards of its row and the row above
/// (hand 10+, back rows 20+), still under an open pile (61+) for a board card.
const LIFT: i32 = 20;

/// What `show` changes on a mark.
type Chip = (
    &'static mut Visibility,
    &'static mut BorderColor,
    &'static mut GlobalZIndex,
    &'static Children,
);

/// Shows each card's mark for its look, drawn above the cards around it.
pub fn show(
    icons: Res<Icons>,
    cards: Query<(&Look, &Children, &GlobalZIndex), With<Slot>>,
    mut chips: Query<Chip, (With<StateMark>, Without<Slot>)>,
    mut images: Query<&mut ImageNode>,
) {
    for (look, kids, card_z) in &cards {
        let shown = if look.dim { None } else { mark(look) };
        for kid in kids {
            let Ok((mut vis, mut ring, mut z, parts)) = chips.get_mut(*kid) else {
                continue;
            };
            z.set_if_neq(GlobalZIndex(card_z.0 + LIFT));
            vis.set_if_neq(match shown {
                Some(_) => Visibility::Inherited,
                None => Visibility::Hidden,
            });
            let Some((icon, color)) = shown else { continue };
            ring.set_if_neq(BorderColor::all(color));
            for part in parts {
                if let Ok(mut image) = images.get_mut(*part) {
                    let handle = icons.get(icon);
                    if image.image != handle {
                        image.image = handle;
                    }
                    image.color = color;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_cards_have_the_mark_beside_them() {
        assert!(beside(Area::Field) && beside(Area::Played));
        for a in [Area::Hand, Area::Shelf, Area::Drawer, Area::Picker] {
            assert!(!beside(a));
        }
    }

    #[test]
    fn a_state_has_its_own_shape_and_the_strongest_wins() {
        let look = |glow, target, selected| Look {
            glow,
            target,
            selected,
            ..Look::default()
        };
        assert_eq!(mark(&look(false, false, false)), None);
        let attack = Look {
            attack: true,
            ..look(true, false, false)
        };
        assert_eq!(mark(&attack).map(|m| m.0), Some(Icon::CrossedSwords));
        let shapes: Vec<Icon> = [
            (true, false, false),
            (true, true, false),
            (true, true, true),
        ]
        .iter()
        .filter_map(|&(g, t, s)| mark(&look(g, t, s)).map(|m| m.0))
        .collect();
        assert_eq!(
            shapes,
            [Icon::PowerLightning, Icon::CardPick, Icon::CheckMark]
        );
    }
}
