//! The book's motion. A spine of the shelf grows into its cover; the cover opens to the left, and closing plays
//! that backwards over a blank open book; a leaf crosses the spread when a page turns. It only plays over what is already drawn: the book is at its new
//! place from the first frame and answers clicks, and under reduced motion nothing plays.

use super::{Book, in_book};
use crate::layout::{book as at, menu};
use crate::look::books::Volume;
use crate::look::theme;
use crate::motion::{self, tween};
use crate::sound::Sound;
use crate::state::Covering;
use crate::{Draw, Playing, Step};
use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use presenter::{BookLocation, Cue, Screen};
use std::f32::consts::PI;

/// A part of a book that its motion places.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Moving {
    /// The whole open book.
    Spread,
    /// The blank open book that a closing one is.
    Husk,
    /// What the cover uncovers last when it opens: the left board, its leaves and its page.
    LeftSide,
    /// The right side: always where it is.
    Still,
    /// The leaf that turns, hinged on the spine.
    Leaf,
    /// Blank paper over the page the leaf will land on, until it has.
    Veil,
    /// The closed book.
    Cover,
    /// What is written on the cover.
    Face,
}

/// What plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A page turns, forward or backward.
    Page { forward: bool },
    /// The cover opens.
    Open(Volume),
    /// The open book closes on its cover.
    Close(Volume),
    /// The book leaves the shelf.
    Take(Volume),
}

impl Kind {
    fn secs(self) -> f32 {
        match self {
            Kind::Page { .. } => 0.55,
            Kind::Open(_) => 0.65,
            Kind::Close(_) => 0.5,
            Kind::Take(_) => 0.45,
        }
    }

    /// From one place in a book to another.
    fn between(volume: Volume, old: BookLocation, new: BookLocation) -> Kind {
        use BookLocation::{Contents, Cover, Page};
        match (old, new) {
            (Cover, _) => Kind::Open(volume),
            (_, Cover) => Kind::Close(volume),
            (Page(a), Page(b)) => Kind::Page { forward: b > a },
            (_, to) => Kind::Page {
                forward: to != Contents,
            },
        }
    }
}

/// The motion in progress, and the seconds since it started.
#[derive(Resource, Default)]
pub(crate) struct Turn(Option<(Kind, f32)>);

impl Turn {
    #[cfg(test)]
    pub(crate) fn playing(&self) -> Option<Kind> {
        self.0.map(|(kind, _)| kind)
    }
}

/// How a part is drawn at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub shown: bool,
    /// From its place, in design pixels.
    pub shift: Vec2,
    pub scale: Vec2,
    /// For the leaf and the veil: where they are, and their color.
    pub sheet: Option<(Rect, Color)>,
}

impl Pose {
    /// A part with nothing playing.
    fn rest(part: Moving) -> Pose {
        Pose {
            shown: !matches!(part, Moving::Husk | Moving::Leaf | Moving::Veil),
            shift: Vec2::ZERO,
            scale: Vec2::ONE,
            sheet: None,
        }
    }
}

/// When the leaf has landed and what is under it starts to show through.
const LANDED: f32 = 0.8;

/// When a closing book has shut, and its cover takes the place of the blank one.
const SHUT: f32 = 0.85;

/// How a part is drawn `k` of the way (0 to 1) through `kind`.
pub fn pose(part: Moving, kind: Kind, k: f32) -> Pose {
    let rest = Pose::rest(part);
    if k >= 1.0 {
        return rest;
    }
    let k = k.max(0.0);
    if let Kind::Close(volume) = kind {
        return closing(part, volume, k);
    }
    let fade = 1.0 - ((k - LANDED) / (1.0 - LANDED)).max(0.0);
    let sheet = |r, color: Color| Pose {
        shown: true,
        sheet: Some((r, color.with_alpha(fade))),
        ..rest
    };
    // The leaf stands on the spine at the half: 1 flat where it starts, -1 flat where it lands.
    let flat = (PI * smooth((k / LANDED).min(1.0))).cos();
    let shade = theme::PAGE.mix(&theme::PAGE_SHADE, 1.0 - flat.abs());
    match (kind, part) {
        (Kind::Page { forward }, Moving::Leaf) => sheet(
            hinged(at::left_page(), at::right_page(), (forward, flat)),
            shade,
        ),
        (Kind::Page { forward: true }, Moving::Veil) => sheet(at::left_page(), theme::PAGE),
        (Kind::Page { forward: false }, Moving::Veil) => sheet(at::right_page(), theme::PAGE),
        // The board: leather outside, paper inside.
        (Kind::Open(volume), Moving::Leaf) => {
            let look = volume.look();
            let out = look.leather.mix(&look.shade, 1.0 - flat.abs());
            let r = hinged(at::board(true), at::board(false), (true, flat));
            sheet(r, if flat > 0.0 { out } else { shade })
        }
        (Kind::Open(_), Moving::LeftSide) => Pose {
            shown: k >= LANDED,
            ..rest
        },
        // The closed book is centered, the open one has its right page beside: it slides over as it opens.
        (Kind::Open(_), Moving::Spread) => Pose {
            shift: Vec2::X * off_center() * (smooth((k / LANDED).min(1.0)) - 1.0),
            ..rest
        },
        (Kind::Take(volume), Moving::Cover) => {
            let (from, to) = (menu::spine(volume), at::cover());
            let from =
                Rect::from_center_size(from.center() - Vec2::Y * menu::SPINE_RISE, from.size());
            let e = tween::ease(k);
            Pose {
                shift: (from.center() - to.center()) * (1.0 - e),
                scale: (from.size() / to.size()).lerp(Vec2::ONE, e),
                ..rest
            }
        }
        (Kind::Take(_), Moving::Face) => Pose {
            shown: k > 0.5,
            ..rest
        },
        _ => rest,
    }
}

/// A part of a closing book: the opening, backwards.
fn closing(part: Moving, volume: Volume, k: f32) -> Pose {
    let rest = Pose::rest(part);
    if k >= SHUT {
        return rest;
    }
    let open = |part| pose(part, Kind::Open(volume), 1.0 - k / SHUT);
    match part {
        Moving::Cover => Pose {
            shown: false,
            ..rest
        },
        // It slides as the open book does.
        Moving::Husk => Pose {
            shown: true,
            ..open(Moving::Spread)
        },
        _ => open(part),
    }
}

/// How far the right page is from the closed cover.
fn off_center() -> f32 {
    at::right_page().min.x - at::cover().min.x
}

/// A leaf hinged on the spine: on the right of it or on the left, as wide as it is `flat`.
fn hinged(left: Rect, right: Rect, (forward, flat): (bool, f32)) -> Rect {
    let on_right = (flat > 0.0) == forward;
    let wide = flat.abs().max(0.01);
    if on_right {
        Rect::new(
            right.min.x,
            right.min.y,
            right.min.x + right.width() * wide,
            right.max.y,
        )
    } else {
        Rect::new(
            left.max.x - left.width() * wide,
            left.min.y,
            left.max.x,
            left.max.y,
        )
    }
}

/// Slow at both ends.
fn smooth(k: f32) -> f32 {
    k * k * (3.0 - 2.0 * k)
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Turn>()
        .add_systems(Update, watch.in_set(Step::Tick))
        .add_systems(Update, animate.in_set(Step::Draw).after(Draw::Screens));
}

/// Where the last frame was.
#[derive(Default, Clone, Copy, PartialEq)]
enum Last {
    #[default]
    Elsewhere,
    Shelf,
    Book(Volume, BookLocation),
}

/// Starts the motion when the book on screen changed place, with the sound of a card, the closest to paper.
fn watch(
    fight: Res<Playing>,
    mut turn: ResMut<Turn>,
    mut last: Local<Last>,
    sound: Option<NonSend<Sound>>,
) {
    let here = match fight.open_book() {
        Some(b) => Last::Book(b.volume, b.at),
        None if fight.cover() == Some(Covering::Screen(Screen::Menu)) => Last::Shelf,
        None => Last::Elsewhere,
    };
    let before = std::mem::replace(&mut *last, here);
    if before == here {
        return;
    }
    let kind = match (before, here) {
        (Last::Shelf, Last::Book(v, BookLocation::Cover)) => Some(Kind::Take(v)),
        (Last::Book(a, old), Last::Book(b, new)) if a == b => Some(Kind::between(b, old, new)),
        _ => None,
    };
    turn.0 = kind.filter(|_| !motion::reduced()).map(|kind| (kind, 0.0));
    if turn.0.is_some()
        && let Some(sound) = &sound
    {
        sound.play(Cue::Card, fight.loudness());
    }
}

/// A moving part, and what its pose sets.
#[derive(QueryData)]
#[query_data(mutable)]
struct Parts {
    part: &'static Moving,
    node: &'static mut Node,
    at: &'static mut UiTransform,
    visibility: &'static mut Visibility,
    fill: &'static mut BackgroundColor,
    edge: &'static mut BorderColor,
}

fn animate(
    time: Res<Time>,
    mut turn: ResMut<Turn>,
    mut parts: Query<Parts>,
    books: Query<(), With<Book>>,
) {
    let Some((kind, t)) = turn.0 else { return };
    let t = t + time.delta_secs();
    let k = t / kind.secs();
    for mut p in &mut parts {
        let pose = pose(*p.part, kind, k);
        p.visibility.set_if_neq(match pose.shown {
            true => Visibility::Inherited,
            false => Visibility::Hidden,
        });
        p.at.set_if_neq(UiTransform {
            translation: Val2::px(pose.shift.x, pose.shift.y),
            scale: pose.scale,
            ..default()
        });
        if let Some((r, color)) = pose.sheet {
            let r = in_book(r);
            (p.node.left, p.node.top) = (px(r.min.x), px(r.min.y));
            (p.node.width, p.node.height) = (px(r.width()), px(r.height()));
            p.fill.set_if_neq(BackgroundColor(color));
            let edge = theme::PAGE_EDGE.with_alpha(color.alpha());
            p.edge.set_if_neq(BorderColor::all(edge));
        }
    }
    turn.0 = (k < 1.0 && !books.is_empty()).then_some((kind, t));
}
