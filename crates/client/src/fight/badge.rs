//! The sacrifice badge: a corner chip on each monster picked as a tribute, with its pick order
//! ("1/2"). On hover the count turns into a × (a second click takes the pick back). Shape and
//! number carry the meaning, not the halo's colour alone.

use crate::fight::sync::Slot;
use crate::input::Hover;
use crate::look::icons::Icons;
use crate::look::theme;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Icon;

/// The chip on a picked tribute.
#[derive(Component, Debug, Clone, Copy)]
pub struct TributeChip;

/// What the chip shows: the count, or the × on hover.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub enum Mark {
    Count,
    Cross,
}

/// The chip of a card picked as a tribute, `(its place, how many)`, in the card's top-right corner.
/// Nothing for a card that isn't picked. Its width is a fifth of the card, at least 16 px.
pub fn chip(
    c: &mut ChildSpawnerCommands,
    icons: &Icons,
    size: Vec2,
    tribute: Option<(usize, usize)>,
) {
    let Some((at, of)) = tribute else { return };
    let side = (size.x * 0.2).max(16.0);
    c.spawn((
        TributeChip,
        Node {
            position_type: PositionType::Absolute,
            top: px(3.0),
            right: px(3.0),
            min_width: px(side),
            height: px(side),
            padding: UiRect::horizontal(px(3.0)),
            column_gap: px(2.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::all(px(side / 2.0)),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        c.spawn(icons.node(Icon::BrokenSkull, side * 0.6, theme::selected()));
        c.spawn((
            Mark::Count,
            theme::text(format!("{at}/{of}"), theme::SMALL, theme::selected()),
        ));
        c.spawn((
            Mark::Cross,
            Visibility::Hidden,
            theme::text("×", theme::SMALL, theme::error()),
        ));
    });
}

/// Swaps the count of a hovered tribute's chip for the ×, and back.
pub fn hover(
    hover: Res<Hover>,
    cards: Query<(&Slot, &Children)>,
    chips: Query<&Children, With<TributeChip>>,
    mut marks: Query<(&mut Visibility, &Mark)>,
) {
    for (slot, kids) in &cards {
        let on = hover.0 == Some(slot.target);
        for kid in kids {
            let Ok(parts) = chips.get(*kid) else { continue };
            for part in parts {
                let Ok((mut vis, mark)) = marks.get_mut(*part) else {
                    continue;
                };
                let want = match (mark, on) {
                    (Mark::Cross, true) | (Mark::Count, false) => Visibility::Inherited,
                    _ => Visibility::Hidden,
                };
                vis.set_if_neq(want);
            }
        }
    }
}
