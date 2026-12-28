//! The inside of a card: its name, level and rarity, icon and numbers, laid out on the frame.

use crate::layout::Layout;
use crate::look::baked::{self, Ask};
use crate::look::card::{marks, name, status};
use crate::look::card_name;
use crate::look::frames;
use crate::look::icons::Icons;
use crate::look::theme::{self, bold, centered, text};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Icon;
use presenter::Voice;
use presenter::view::CardView;

/// The size of the text on the artwork's panels, as a share of the card's height (the panels are 0.11–0.12).
const PANEL_TEXT: f32 = 0.085;
/// How far the stats sit above the middle of their plates, as a share of the card's height.
const STAT_LIFT: f32 = 0.012;
/// The stat icon beside a number, as a share of the number's size.
const STAT_ICON: f32 = 0.7;

/// The most digits a stat is sized for: every card's stats share one size, so 2100 still fits.
const STAT_DIGITS: f32 = 4.0;

/// The stat size, the same on every card: as large as the plate's height allows, smaller when an
/// icon and `STAT_DIGITS` digits (about 0.65 of the size each, bold) would not fit across `width`.
fn stat_size(size: f32, width: f32) -> f32 {
    let per_size = STAT_ICON + 0.65 * STAT_DIGITS;
    ((width - 3.0 - 10.0) / per_size).min(size)
}

/// What the parts of a face share: the card's size and the text sizes that follow from it.
#[derive(Clone, Copy)]
struct Fit {
    size: Vec2,
    layout: Layout,
    /// The small text: level, flat name, flat numbers.
    small: f32,
    /// A phone's field card is short: the level and the rarity (the name's color) give way.
    low: bool,
    /// The frame has artwork, with its panels.
    art: bool,
    /// The card has its own picture: the name, the level and the numbers are all the text on it.
    picture: bool,
    /// The card's frame, picture or icon and name are one texture built by `cardgen`: not drawn again here.
    baked: bool,
    /// Text on the artwork's panels grows with the card: they are a fixed share of its height.
    on_panel: f32,
}

pub fn face(
    c: &mut ChildSpawnerCommands,
    icons: &Icons,
    voice: Voice,
    v: &CardView,
    (size, layout): (Vec2, Layout),
) {
    let big = size.x > 140.0;
    let small = if big || layout.compact() {
        15.0
    } else {
        theme::SMALL
    };
    let art = frames::has_art(size);
    let picture = art.then(|| icons.picture(&v.id)).flatten();
    let has_picture = picture.is_some();
    let baked = art.then(|| baked(icons, voice, v, size)).flatten();
    let fit = Fit {
        picture: has_picture,
        baked: baked.is_some(),
        size,
        layout,
        small,
        low: layout.compact() && size.y < 96.0,
        art,
        on_panel: (size.y * PANEL_TEXT)
            .max(small)
            .min(size.y * frames::PANEL_HEIGHT * 0.8),
    };
    if let Some(card) = baked {
        c.spawn(card);
    } else {
        if let Some(picture) = picture {
            c.spawn(picture);
        }
        c.spawn(icons.frame(v.kind, art, v.atk.is_some()));
        title(c, v, voice, fit);
    }
    if !fit.low && !fit.baked {
        meta_row(c, icons, v, fit);
    }
    // On a picture: no icon over it, no status lines.
    let lines = if fit.picture || fit.baked {
        Vec::new()
    } else {
        status(v, voice)
    };
    middle(c, icons, v, &lines, fit);
    if !fit.low {
        for line in lines {
            c.spawn(text(line, theme::TINY, theme::MUTED));
        }
    }
    if fit.picture || fit.baked {
        band(c, icons, &marks(v, voice));
    }
    let Some(atk) = v.atk else { return };
    if art {
        stats_art(c, icons, v, atk, fit);
    } else {
        stats_flat(c, icons, v, small);
    }
}

/// The band across a card's picture that says its state, one line per mark.
#[derive(Component, Debug, Clone, Copy)]
pub struct StateBand;

fn band(c: &mut ChildSpawnerCommands, icons: &Icons, marks: &[(Icon, String)]) {
    if marks.is_empty() {
        return;
    }
    c.spawn((
        StateBand,
        Node {
            position_type: PositionType::Absolute,
            top: percent(38.0),
            left: px(0.0),
            right: px(0.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::vertical(px(2.0)),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        for (icon, word) in marks {
            c.spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(4.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|c| {
                c.spawn(icons.node(*icon, theme::TINY, theme::TEXT));
                c.spawn(bold(word.clone(), theme::TINY, theme::TEXT));
            });
        }
    });
}

/// The card as one texture from `cardgen`, filling the card; `None` for a hidden or face-down card.
fn baked(icons: &Icons, voice: Voice, v: &CardView, size: Vec2) -> Option<impl Bundle + use<>> {
    let card = v.card.filter(|_| !v.face_down && !v.id.is_empty())?;
    let handle = icons.baked().get(Ask {
        name: voice.card(card),
        lang: voice.lang,
        width: baked::width_for(size.x),
        view: v,
    });
    Some((
        ImageNode::new(handle),
        Node {
            position_type: PositionType::Absolute,
            left: px(0.0),
            top: px(0.0),
            right: px(0.0),
            bottom: px(0.0),
            ..default()
        },
        Pickable::IGNORE,
    ))
}

/// The name: on the artwork's panel, or as a line of the flat card.
fn title(c: &mut ChildSpawnerCommands, v: &CardView, voice: Voice, fit: Fit) {
    let title = name(v, voice);
    let [nl, nt, nr, nb] = frames::NAME_PANEL;
    let (w, h) = (fit.size.x, fit.size.y);
    if !fit.art {
        // The same lines, in the same proportion, as on the artwork: a card does not change with its size.
        let (shown, size) = card_name::fit(&title, w, h);
        c.spawn((
            bold(shown, size, theme::rarity_color(v.rarity)),
            TextLayout::justify(Justify::Center),
        ));
        return;
    }
    c.spawn((
        Node {
            margin: UiRect::new(px(nl * w), px(0.0), px(nt * h), px(0.0)),
            width: px((nr - nl) * w),
            height: px((nb - nt) * h),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            overflow: Overflow::clip(),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        let (shown, size) = card_name::fit(&title, w, h);
        c.spawn((
            bold(shown, size, theme::ink_rarity_color(v.rarity)),
            TextLayout::justify(Justify::Center),
            bevy::text::LineHeight::RelativeToFont(1.0),
        ));
    });
}

/// The level (or cortege rating) of a card drawn flat; on the artwork it is baked into the card.
fn meta_row(c: &mut ChildSpawnerCommands, icons: &Icons, v: &CardView, fit: Fit) {
    let small = fit.small;
    let number = v.level > 0 || v.cortege_rating > 0;
    if !number {
        return;
    }
    c.spawn((
        Node {
            align_items: AlignItems::Center,
            column_gap: px(3.0),
            padding: UiRect::right(px(3.0)),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        let (icon, n) = if v.cortege_rating > 0 {
            (Icon::LinkedRings, v.cortege_rating)
        } else {
            (Icon::FlatStar, v.level)
        };
        c.spawn(icons.node(icon, small, theme::MUTED));
        c.spawn(text(n.to_string(), small, theme::MUTED));
    });
}

/// The big icon, or on a low card what it says in the icon's place.
fn middle(c: &mut ChildSpawnerCommands, icons: &Icons, v: &CardView, lines: &[String], fit: Fit) {
    let icon = (!fit.low || lines.is_empty())
        .then_some(v.icon)
        .filter(|_| !fit.picture && !fit.baked);
    let color = theme::kind_color(v.kind);
    c.spawn((
        Node {
            flex_grow: 1.0,
            min_height: px(0.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            overflow: Overflow::clip(),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        let Some(icon) = icon else {
            for line in lines {
                c.spawn(centered(line.clone(), theme::TINY, theme::MUTED));
            }
            return;
        };
        let dim = if v.face_down { 0.45 } else { 0.95 };
        let side = match (fit.low, fit.layout.compact()) {
            (true, _) => 18.0,
            (false, true) => fit.size.y * 0.2,
            (false, false) => fit.size.x.min(fit.size.y) * 0.42,
        };
        c.spawn(icons.node(icon, side, color.with_alpha(dim)));
    });
}

/// The numbers on the artwork's two side panels.
fn stats_art(c: &mut ChildSpawnerCommands, icons: &Icons, v: &CardView, atk: i32, fit: Fit) {
    let (w, h) = (fit.size.x, fit.size.y);
    let on_panel = fit.on_panel;
    let [ll, lt, lr, lb] = frames::LEFT_PANEL;
    let [rl, _, rr, _] = frames::RIGHT_PANEL;
    c.spawn((
        Node {
            margin: UiRect::new(px(ll * w), px(0.0), px(0.0), px((1.0 - lb + STAT_LIFT) * h)),
            height: px((lb - lt) * h),
            ..default()
        },
        crate::look::shrink::Shrink,
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        // One size for both, and for every card: the tighter plate sets it.
        let (left, right) = ((ll, lr), (rl, rr - 0.07));
        let size = [left, right]
            .into_iter()
            .map(|(l, r)| stat_size(on_panel * 0.85, (r - l) * w))
            .fold(f32::MAX, f32::min);
        let stat = |c: &mut ChildSpawnerCommands, icon: Icon, n: i32, (l, r): (f32, f32)| {
            let color = frames::INK;
            c.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px((l - ll) * w),
                    width: px((r - l) * w),
                    height: percent(100.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: px(3.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|c| {
                c.spawn(icons.node(icon, size * STAT_ICON, color));
                c.spawn(bold(n.to_string(), size, color));
            });
        };
        stat(c, Icon::Broadsword, atk, left);
        if let Some(def) = v.def {
            // The vines at the right corner cover the end of the plate: the defense sits left of its middle.
            stat(c, Icon::Shield, def, right);
        }
    });
}

/// The numbers of a card in a flat frame: attack at the left, defense at the right.
fn stats_flat(c: &mut ChildSpawnerCommands, icons: &Icons, v: &CardView, small: f32) {
    let Some(atk) = v.atk else { return };
    c.spawn((
        Node {
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        let stat = |c: &mut ChildSpawnerCommands, icon: Icon, n: i32| {
            let color = theme::TEXT;
            c.spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(3.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|c| {
                c.spawn(icons.node(icon, small, color));
                c.spawn(bold(n.to_string(), small, color));
            });
        };
        stat(c, Icon::Broadsword, atk);
        if let Some(def) = v.def {
            stat(c, Icon::Shield, def);
        }
    });
}
