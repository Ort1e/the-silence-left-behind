//! The start menu's bookshelf: a case of boards, and the books standing in it spine out, each with its own
//! leather, size and bands (`look::books`), the title written along the spine, and a badge when something in the
//! book was not looked at yet. Drawn in code only. A click on a spine opens the book.
//!
//! What is clicked is a still box as large as the spine; the spine drawn in it rises when it is pointed at or has
//! a controller's focus. If the clicked box moved too, a pointer on its foot would lose it, again and again.

use crate::input::{Clickable, Hover};
use crate::layout::menu;
use crate::look::books::{self, Volume};
use crate::look::{hit_box, theme};
use crate::motion;
use crate::target::{Go, Target};
use crate::{Playing, Step};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

/// The title's size on a spine.
const TITLE_SIZE: f32 = theme::HEADING;
/// The badge's diameter.
const BADGE: f32 = 16.0;
/// Seconds of a spine's rise.
const RISE: f32 = 0.12;

/// One book standing on the shelf.
pub struct Spine<'a> {
    pub volume: Volume,
    /// The title written along the spine.
    pub title: &'a str,
    /// Something in the book was not looked at yet: the badge on the spine.
    pub new: bool,
}

/// The badge on a spine with something not looked at yet (`Spine::new`): tests find it by this.
#[derive(Component)]
pub struct Badge;

/// The drawn spine of a book, in its still clickable box: what it opens, and how far it has risen (0 to 1).
#[derive(Component)]
pub(crate) struct Drawn {
    target: Target,
    up: f32,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, rise.in_set(Step::Draw).after(crate::Draw::Screens));
}

/// The shelf, filling its parent (`menu::BOOKSHELF`): the boards around, the books on the lowest one.
pub fn shelf(c: &mut ChildSpawnerCommands, books: &[Spine]) {
    c.spawn((
        Node {
            width: percent(100.0),
            height: percent(100.0),
            border: px(menu::PLANK).all(),
            border_radius: BorderRadius::all(px(theme::RADIUS_BOX)),
            column_gap: px(menu::SPINE_GAP),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::FlexEnd,
            ..default()
        },
        BackgroundColor(theme::WOOD_BACK),
        BorderColor {
            top: theme::WOOD,
            left: theme::WOOD,
            right: theme::WOOD,
            bottom: theme::WOOD_EDGE,
        },
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        for book in books {
            spine(c, book);
        }
    });
}

/// One book: the still box that is clicked, and its spine drawn in it.
fn spine(c: &mut ChildSpawnerCommands, book: &Spine) {
    let look = book.volume.look();
    let target = Target::Screen(Go::Nav(book.volume.take()));
    c.spawn((
        Node {
            width: px(look.spine.x),
            height: px(look.spine.y),
            flex_shrink: 0.0,
            ..default()
        },
        Clickable(target),
    ))
    .with_children(|c| {
        let round = ColorStop::percent;
        let mut drawn = c.spawn((
            Drawn { target, up: 0.0 },
            Node {
                width: percent(100.0),
                height: percent(100.0),
                border: px(theme::EDGE).all(),
                border_radius: BorderRadius::top(px(theme::RADIUS_PANEL)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            // Rounded: the light falls left of its middle.
            BackgroundGradient::from(LinearGradient::to_right(vec![
                round(look.shade, 0.0),
                round(look.leather, 35.0),
                round(look.leather, 55.0),
                round(look.shade, 100.0),
            ])),
            BorderColor::all(look.shade),
            UiTransform::default(),
            Pickable::IGNORE,
        ));
        drawn.with_children(|c| {
            for &at in look.bands {
                books::band(c, at, percent(100.0));
            }
            // One line, turned a quarter turn to read bottom to top.
            c.spawn((
                Text::new(book.title),
                theme::font(TITLE_SIZE),
                TextColor(books::TITLE),
                TextLayout::no_wrap(),
                UiTransform::from_rotation(Rot2::degrees(-90.0)),
                Pickable::IGNORE,
            ));
            if book.new {
                badge(c, look.spine.x);
            }
        });
    });
}

/// The badge, a dot under the top bands of a spine `width` wide.
fn badge(c: &mut ChildSpawnerCommands, width: f32) {
    c.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px((width - BADGE) / 2.0 - theme::EDGE),
            top: percent(17.0),
            width: px(BADGE),
            height: px(BADGE),
            border_radius: BorderRadius::all(px(BADGE / 2.0)),
            ..default()
        },
        BackgroundColor(theme::GLOW),
        Badge,
        Pickable::IGNORE,
    ));
}

/// The pointed spine rises out of the row and its edge lights up; at once under reduced motion.
fn rise(
    time: Res<Time>,
    fight: Res<Playing>,
    hover: Res<Hover>,
    mut spines: Query<(&mut Drawn, &mut UiTransform, &mut BorderColor)>,
) {
    for (mut drawn, mut at, mut edge) in &mut spines {
        let Target::Screen(go) = drawn.target else {
            continue;
        };
        let pointed = hover.0 == Some(drawn.target) && fight.can(go);
        let step = if motion::reduced() {
            1.0
        } else {
            time.delta_secs() / RISE
        };
        let up = (drawn.up + if pointed { step } else { -step }).clamp(0.0, 1.0);
        if drawn.up != up {
            drawn.up = up;
        }
        at.set_if_neq(UiTransform::from_translation(Val2::px(
            0.0,
            -menu::SPINE_RISE * up,
        )));
        let rest = books::GILT.with_alpha(0.35);
        edge.set_if_neq(BorderColor::all(hit_box::border(
            rest, pointed, false, None,
        )));
    }
}
