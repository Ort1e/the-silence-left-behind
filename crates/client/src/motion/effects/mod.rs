//! What the events show besides cards changing place: attacks, hits, flights to the piles,
//! numbers, the turn banner. Everything here goes away by itself.

mod banner;
mod launch;
mod scene;

pub use launch::start;
pub use scene::{EntranceScene, entrance};

use crate::layout::Layout;
use crate::look::card;
use crate::look::card_face;
use crate::look::icons::Icons;
use crate::look::theme::text;
use crate::look::z;
use crate::motion::tween::{Pose, ease, put};
use crate::{Playing, Step, place};
use bevy::ecs::query::QueryData;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use presenter::Voice;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Act {
    /// Towards the target, until the attack hits or is dropped.
    Lean(Vec2),
    Strike(Vec2),
    Shake,
    Flash(Color),
}

/// What the cards of the board are doing, by stage id.
#[derive(Resource, Default)]
pub struct Acts(Vec<Running>);

#[derive(Debug, Clone, Copy)]
struct Running {
    id: u32,
    act: Act,
    t: f32,
    secs: f32,
}

impl Acts {
    fn start(&mut self, id: u32, act: Act, secs: f32) {
        let t = 0.0;
        self.0.push(Running { id, act, t, secs });
    }

    fn stop_lean(&mut self, id: Option<u32>) {
        self.0
            .retain(|a| !matches!(a.act, Act::Lean(_)) || id.is_some_and(|id| id != a.id));
    }

    pub fn none(&self) -> bool {
        self.0.is_empty()
    }

    /// How far from its place the card is drawn.
    pub fn offset(&self, id: u32) -> Option<Vec2> {
        if super::reduced() {
            return None;
        }
        let mine = self.0.iter().filter(|a| a.id == id);
        mine.filter_map(|a| {
            let k = (a.t / a.secs).clamp(0.0, 1.0);
            match a.act {
                Act::Lean(way) => Some(lean(way) * ease(k)),
                Act::Strike(way) => Some(strike(way, k)),
                Act::Shake => Some(Vec2::new(shake(k), 0.0)),
                Act::Flash(_) => None,
            }
        })
        .reduce(|a, b| a + b)
    }

    /// An attacker is drawn over its target.
    pub fn attacks(&self, id: u32) -> bool {
        let attack = |a: &Running| matches!(a.act, Act::Lean(_) | Act::Strike(_));
        self.0.iter().any(|a| a.id == id && attack(a))
    }

    /// Its border, if it flashes.
    pub fn color(&self, id: u32) -> Option<Color> {
        self.0.iter().rev().find_map(|a| match a.act {
            Act::Flash(c) if a.id == id => Some(c),
            _ => None,
        })
    }
}

/// Where the attacker waits for the answer.
fn lean(way: Vec2) -> Vec2 {
    way.clamp_length_max(26.0)
}

/// Hits at this part of a strike.
const IMPACT: f32 = 0.4;
const STRIKE: f32 = 0.45;

fn strike(way: Vec2, k: f32) -> Vec2 {
    let far = way * 0.75;
    if k < IMPACT {
        lean(way).lerp(far, (k / IMPACT).powi(2))
    } else {
        far * (1.0 - ease((k - IMPACT) / (1.0 - IMPACT)))
    }
}

/// Still until the strike hits.
fn shake(k: f32) -> f32 {
    if k < IMPACT {
        return 0.0;
    }
    let k = (k - IMPACT) / (1.0 - IMPACT);
    (k * 28.0).sin() * 11.0 * (1.0 - k)
}

/// A node of its own that moves, fades and goes away.
#[derive(Component, Debug, Clone, Copy)]
pub struct Passing {
    from: Pose,
    to: Pose,
    size: Vec2,
    t: f32,
    secs: f32,
    fade: bool,
    /// Moves to the end; a banner or an announced card stays a while first.
    hold: f32,
}

impl Passing {
    /// From one pose to the other from now, without the wait of a banner.
    fn new((from, to): (Pose, Pose), size: Vec2, secs: f32, fade: bool) -> Passing {
        Passing {
            from,
            to,
            size,
            t: 0.0,
            secs,
            fade,
            hold: 0.0,
        }
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Acts>()
        .add_systems(Update, (release, advance).chain().in_set(Step::Draw));
}

/// Stops everything at once.
pub fn clear(commands: &mut Commands, acts: &mut Acts, passing: &Query<Entity, With<Passing>>) {
    acts.0.clear();
    for e in passing {
        commands.entity(e).despawn();
    }
}

fn pose(r: Rect, size: Vec2) -> Pose {
    Pose {
        center: r.center(),
        angle: 0.0,
        scale: r.height() / size.y,
    }
}

fn ghost(
    commands: &mut Commands,
    (icons, voice, layout): (&Icons, Voice, Layout),
    view: &presenter::view::CardView,
    mut passing: Passing,
) {
    // Reduced motion: it fades where it is.
    if super::reduced() {
        passing.to = passing.from;
    }
    let (from, size) = (passing.from, passing.size);
    let r = Rect::from_center_size(from.center, size);
    commands
        .spawn((
            card::frame(r),
            passing,
            GlobalZIndex(z::CARD_PASSING),
            UiTransform::from_scale(Vec2::splat(from.scale)),
        ))
        .insert(Pickable::IGNORE)
        .with_children(|c| card_face::face(c, icons, voice, view, (size, layout)));
}

/// A text that rises and fades.
fn label(commands: &mut Commands, s: &str, (size, color): (f32, Color), at: Vec2, secs: f32) {
    let area = Vec2::new(300.0, 60.0);
    let at_pose = |center| Pose {
        center,
        angle: 0.0,
        scale: 1.0,
    };
    commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..place(Rect::from_center_size(at, area))
            },
            Passing::new(
                (
                    at_pose(at),
                    at_pose(if super::reduced() {
                        at
                    } else {
                        at - Vec2::new(0.0, 46.0)
                    }),
                ),
                area,
                secs,
                true,
            ),
            GlobalZIndex(z::FLOATING_TEXT),
            UiTransform::IDENTITY,
            Pickable::IGNORE,
        ))
        .with_child((
            text(s, size, color),
            TextShadow {
                offset: Vec2::splat(2.0),
                color: Color::BLACK,
            },
        ));
}

/// A passing node, where it is and what of it fades.
#[derive(QueryData)]
#[query_data(mutable)]
struct Passer {
    entity: Entity,
    passing: &'static mut Passing,
    node: &'static mut Node,
    transform: &'static mut UiTransform,
    back: Option<&'static mut BackgroundColor>,
    border: Option<&'static mut BorderColor>,
    shadow: Option<&'static mut BoxShadow>,
}

/// An attack that is over without a hit: the attacker goes back.
fn release(fight: Res<Playing>, mut acts: ResMut<Acts>) {
    if !fight.attack_pending() && acts.0.iter().any(|a| matches!(a.act, Act::Lean(_))) {
        acts.stop_lean(None);
    }
}

/// What a passing node holds: its texts and pictures.
#[derive(SystemParam)]
struct Inside<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    texts: Query<'w, 's, &'static mut TextColor>,
    images: Query<'w, 's, &'static mut ImageNode>,
}

impl Inside<'_, '_> {
    fn fade(&mut self, e: Entity, alpha: f32) {
        for c in self.children.iter_descendants(e) {
            if let Ok(mut t) = self.texts.get_mut(c) {
                t.0.set_alpha(alpha);
            }
            if let Ok(mut i) = self.images.get_mut(c) {
                i.color.set_alpha(alpha);
            }
        }
    }
}

fn advance(
    time: Res<Time>,
    mut commands: Commands,
    mut acts: ResMut<Acts>,
    mut passing: Query<Passer>,
    mut inside: Inside,
) {
    let dt = time.delta_secs();
    if !acts.0.is_empty() {
        for a in &mut acts.0 {
            a.t += dt;
        }
        acts.0
            .retain(|a| matches!(a.act, Act::Lean(_)) || a.t < a.secs);
    }
    for mut passer in &mut passing {
        let (e, p) = (passer.entity, &mut passer.passing);
        p.t += dt;
        let k = p.t / p.secs;
        if k >= 1.0 {
            commands.entity(e).despawn();
            continue;
        }
        let way = if p.hold > 0.0 { k * 4.0 } else { k };
        put(
            &mut passer.node,
            &mut passer.transform,
            Pose::between(p.from, p.to, ease(way)),
            p.size,
        );
        if !p.fade {
            continue;
        }
        let start = p.hold.max(0.5);
        let alpha = 1.0 - ((k - start) / (1.0 - start)).clamp(0.0, 1.0);
        if alpha >= 1.0 {
            continue;
        }
        if let Some(mut b) = passer.back {
            b.0.set_alpha(alpha);
        }
        if let Some(mut b) = passer.border {
            *b = BorderColor::all(b.top.with_alpha(alpha));
        }
        if let Some(mut s) = passer.shadow {
            s.0.clear();
        }
        inside.fade(e, alpha);
    }
}
