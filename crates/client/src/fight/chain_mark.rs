//! The chain's numbers: a chip on each card with a link, from the second link until it has resolved. A number is a
//! chain shape and a digit; the one resolving is bigger and ringed, a cancelled one is crossed out. Never a color alone.

use crate::fight::hud::PowerBox;
use crate::fight::hud::{at_work, pointing};
use crate::input::Hover;
use crate::layout;
use crate::layout::Stage;
use crate::look::icons::Icons;
use crate::look::theme;
use crate::look::z;
use crate::{Playing, Step};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::{Icon, Place, Spot};

/// The chips of one place, side by side.
#[derive(Component, Debug, Clone, Copy)]
pub struct ChainChips;

/// Where chips go: on a card or a pile, or on your power's button.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum At {
    Rect(Rect),
    Power,
}

/// One link's number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Number {
    pub number: usize,
    /// It is the one resolving.
    pub now: bool,
    pub cancelled: bool,
}

/// The numbers to show, by place, in the order of their first link.
pub fn marks(stage: &Stage) -> Vec<(At, Vec<Number>)> {
    let mut out: Vec<(At, Vec<Number>)> = Vec::new();
    // The fight is over: nothing left to resolve.
    if stage.outcome.is_some() {
        return out;
    }
    for (i, link) in stage.chain.iter().enumerate() {
        let at = match link.spot {
            None => At::Power,
            Some(Spot::Played) => At::Rect(layout::preview_card()),
            Some(spot) => At::Rect(stage.rect(Place {
                who: link.who,
                spot,
            })),
        };
        let number = Number {
            number: i + 1,
            now: stage.resolving && i + 1 == stage.chain.len(),
            cancelled: link.negated,
        };
        match out.iter_mut().find(|(a, _)| *a == at) {
            Some((_, numbers)) => numbers.push(number),
            None => out.push((at, vec![number])),
        }
    }
    out
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, show.in_set(Step::Draw));
}

fn show(
    mut commands: Commands,
    (fight, hover): (Res<Playing>, Res<Hover>),
    icons: Res<Icons>,
    (old, power): (
        Query<Entity, With<ChainChips>>,
        Query<Entity, With<PowerBox>>,
    ),
    mut shown: Local<Vec<(At, Vec<Number>)>>,
) {
    let mut now = marks(fight.playback.stage());
    // Another card read where the card at work is: its numbers are not that one's.
    let other = !fight.picking.taken()
        && pointing(&fight, hover.0).is_some_and(|t| at_work(&fight) != Some(t));
    if other {
        let slot = At::Rect(layout::preview_card());
        now.retain(|(at, _)| *at != slot);
    }
    let gone = old.is_empty() && !now.is_empty();
    if *shown == now && !gone {
        return;
    }
    for e in &old {
        commands.entity(e).despawn();
    }
    let side = 30.0;
    for (at, numbers) in &now {
        let corner = |left: f32, top: f32| Node {
            position_type: PositionType::Absolute,
            left: px(left),
            top: px(top),
            column_gap: px(3.0),
            align_items: AlignItems::Center,
            ..default()
        };
        let row = (ChainChips, GlobalZIndex(z::CHAIN_MARK), Pickable::IGNORE);
        match *at {
            At::Rect(r) => {
                commands
                    .spawn((row, corner(r.min.x + 3.0, r.min.y + 3.0)))
                    .with_children(|c| chips(c, &icons, numbers, side));
            }
            At::Power => {
                for button in &power {
                    commands
                        .spawn((row, corner(0.0, -side / 2.0), ChildOf(button)))
                        .with_children(|c| chips(c, &icons, numbers, side));
                }
            }
        }
    }
    *shown = now;
}

fn chips(c: &mut ChildSpawnerCommands, icons: &Icons, numbers: &[Number], side: f32) {
    for n in numbers {
        let side = if n.now { side * 1.4 } else { side };
        let ink = if n.cancelled {
            theme::MUTED
        } else {
            theme::selected()
        };
        let ring = if n.now {
            theme::selected()
        } else {
            theme::PANEL_EDGE
        };
        c.spawn((
            Node {
                min_width: px(side),
                height: px(side),
                padding: UiRect::horizontal(px(4.0)),
                column_gap: px(2.0),
                border: px(if n.now { 3.0 } else { 1.0 }).all(),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(side / 2.0)),
                ..default()
            },
            BackgroundColor(theme::PANEL),
            BorderColor::all(ring),
            Pickable::IGNORE,
        ))
        .with_children(|c| {
            c.spawn(icons.node(Icon::CrossedChains, side * 0.55, ink));
            c.spawn(theme::text(n.number.to_string(), theme::SMALL, ink));
            if n.cancelled {
                c.spawn(theme::text("×", theme::LABEL, theme::error()));
            }
        });
    }
}
