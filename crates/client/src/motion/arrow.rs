//! The arrow: from a held card that waits for its target to the pointer, or from an enemy attacker to its target.

use crate::input::PointerAt;
use crate::layout;
use crate::look::theme;
use crate::look::z;
use crate::state::Fight;
use crate::target::Target;
use crate::{Playing, Step};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use presenter::Verb;
use presenter::Who;
use presenter::Zone;

#[derive(Component)]
struct Shaft;

#[derive(Component)]
struct Head;

const WIDTH: f32 = 8.0;
const HEAD: f32 = 24.0;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn)
        .add_systems(Update, draw.in_set(Step::Draw));
}

fn spawn(mut commands: Commands) {
    let node = |w: f32, h: f32| Node {
        position_type: PositionType::Absolute,
        width: px(w),
        height: px(h),
        border_radius: BorderRadius::all(px(4.0)),
        ..default()
    };
    commands.spawn((
        Shaft,
        node(0.0, WIDTH),
        BackgroundColor(theme::error()),
        GlobalZIndex(z::ARROW_SHAFT),
        UiTransform::IDENTITY,
        Visibility::Hidden,
        Pickable::IGNORE,
    ));
    commands.spawn((
        Head,
        node(HEAD, HEAD),
        BackgroundColor(theme::error()),
        GlobalZIndex(z::ARROW_HEAD),
        UiTransform::from_rotation(Rot2::degrees(45.0)),
        Visibility::Hidden,
        Pickable::IGNORE,
    ));
}

fn center(f: &Fight, who: Who, z: usize) -> Option<Vec2> {
    middle(f, who, Zone::Monster(z))
}

fn middle(f: &Fight, who: Who, zone: Zone) -> Option<Vec2> {
    let n = f.session.bout.table()?.zones(who, zone);
    Some(layout::zone(who, zone, n).center())
}

/// The held card attacks, or is about to.
fn attacks(f: &Fight) -> bool {
    f.picking.selection().is_some_and(|s| {
        s.verbs() == [Verb::Attack]
            || (f.picking.dragging().is_some() && s.verbs().contains(&Verb::Attack))
    })
}

/// Both ends, if there is an arrow.
pub fn ends(f: &Fight, pointer: Option<Vec2>) -> Option<(Vec2, Vec2)> {
    if let Some((attacker, target)) = f.attack_window().filter(|_| !f.choosing()) {
        let to = match target {
            Some(t) => center(f, Who::Player, t)?,
            None => layout::life(Who::Player),
        };
        return Some((center(f, Who::Enemy, attacker)?, to));
    }
    let Some(Target::Field(Who::Player, zone)) = f.picking.held() else {
        return None;
    };
    (attacks(f) || f.choosing()).then_some((middle(f, Who::Player, zone)?, pointer?))
}

/// The arrow's two nodes, and the color of both.
#[derive(SystemParam)]
struct ArrowNodes<'w, 's> {
    shaft: Query<'w, 's, ShaftPlace, (With<Shaft>, Without<Head>)>,
    head: Query<'w, 's, HeadPlace, (With<Head>, Without<Shaft>)>,
    paint: Query<'w, 's, &'static mut BackgroundColor, EitherNode>,
}

type ShaftPlace = (
    &'static mut Node,
    &'static mut UiTransform,
    &'static mut Visibility,
);
type HeadPlace = (&'static mut Node, &'static mut Visibility);
type EitherNode = Or<(With<Shaft>, With<Head>)>;

fn draw(fight: Res<Playing>, pointer: Res<PointerAt>, mut arrow: ArrowNodes) {
    let (Ok((mut node, mut transform, mut visible)), Ok((mut tip, mut tip_visible))) =
        (arrow.shaft.single_mut(), arrow.head.single_mut())
    else {
        return;
    };
    let Some((a, b)) = ends(&fight, pointer.0) else {
        visible.set_if_neq(Visibility::Hidden);
        tip_visible.set_if_neq(Visibility::Hidden);
        return;
    };
    let attack =
        attacks(&fight) || (fight.picking.held().is_none() && fight.attack_window().is_some());
    let color = if attack {
        theme::error()
    } else {
        theme::target()
    };
    for mut p in &mut arrow.paint {
        p.set_if_neq(BackgroundColor(color));
    }
    visible.set_if_neq(Visibility::Inherited);
    tip_visible.set_if_neq(Visibility::Inherited);
    let (mid, way) = ((a + b) / 2.0, b - a);
    // A node turns around its center.
    node.left = px(mid.x - way.length() / 2.0);
    node.top = px(mid.y - WIDTH / 2.0);
    node.width = px(way.length());
    transform.rotation = Rot2::radians(way.y.atan2(way.x));
    tip.left = px(b.x - HEAD / 2.0);
    tip.top = px(b.y - HEAD / 2.0);
}
