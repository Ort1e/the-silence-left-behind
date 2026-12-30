//! Gear: the tile of a piece (the boss's choice, the Reminder, the traveler's page) and the boss's choice.

use super::{frame, scene};
use crate::input::Clickable;
use crate::layout::sizes;
use crate::look::card;
use crate::look::hit_box;
use crate::look::icons::Icons;
use crate::look::theme::{self, centered};
use crate::state::Fight;
use crate::target::{Go, OverGo, RunGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::{GearOfferView, PieceView};
use presenter::{Icon, Rarity};

const WIDTH: f32 = 340.0;

/// What a tile shows and does.
pub struct Tile<'a> {
    /// Over the name: the slot, the bag, a price.
    pub label: Option<&'a str>,
    /// The picture of an empty place.
    pub icon: Icon,
    pub piece: Option<&'a PieceView>,
    /// The words of an empty place.
    pub empty: &'a str,
    pub chosen: bool,
    /// A click on it does this; none for an empty place.
    pub go: Option<Go>,
    pub width: f32,
    /// The set's line too, where there is room.
    pub set: bool,
    /// The picture, where there is room.
    pub picture: bool,
}

/// A piece's slot picture, name, stats and set.
pub fn tile(c: &mut ChildSpawnerCommands, icons: &Icons, t: Tile) {
    let edge = if t.chosen {
        theme::selected()
    } else if t.piece.is_some() && t.go.is_some() {
        // Gold is for what can be picked: a piece only read has none.
        theme::GLOW
    } else {
        theme::PANEL_EDGE
    };
    let node = Node {
        width: px(t.width),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(4.0),
        padding: px(sizes::SPACE_S).all(),
        border: px(3.0).all(),
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..default()
    };
    let mut tile = c.spawn((
        node,
        BackgroundColor(theme::PANEL),
        BorderColor::all(edge),
        hit_box::Edge(edge),
    ));
    if let Some(go) = t.go {
        tile.insert(Clickable(Target::Screen(go)));
    }
    tile.with_children(|c| {
        // With no picture there is no room for the rarity's line either: its pips join the label.
        let pips = t.piece.filter(|_| !t.picture).map(|p| p.rarity);
        if let Some(label) = t.label {
            heading(c, label, pips);
        }
        let icon = t.piece.map_or(t.icon, |p| p.icon);
        // A piece's picture takes its rarity's color; the pips and the word say it without color.
        let tint = t
            .piece
            .map_or(theme::MUTED, |p| theme::rarity_color(Some(p.rarity)));
        if t.picture {
            c.spawn(icons.node(icon, 40.0, tint));
        }
        let Some(p) = t.piece else {
            c.spawn(centered(t.empty.to_owned(), theme::BODY_S, theme::MUTED));
            return;
        };
        c.spawn(centered(p.name.clone(), theme::BODY, theme::TEXT));
        if t.picture {
            card::rarity_word(c, &p.rarity_name, p.rarity);
        }
        c.spawn(centered(p.stats.clone(), theme::BODY_S, theme::GLOW));
        // What the binder says of it: how tempered, and whether it has just been recorded.
        for words in [&p.tempered, &p.new].into_iter().flatten() {
            c.spawn(centered(words.clone(), theme::NOTE, theme::TEXT));
        }
        if let Some(worn) = &p.worn {
            c.spawn(centered(worn.clone(), theme::NOTE, theme::MUTED));
        }
        if let Some(effect) = &p.effect {
            c.spawn(centered(effect.clone(), theme::NOTE, theme::TEXT));
        }
        if let Some(set) = p.set.as_ref().filter(|_| t.set) {
            c.spawn(centered(set.clone(), theme::NOTE, theme::MUTED));
        }
    });
}

/// The line over a tile's name.
fn heading(c: &mut ChildSpawnerCommands, label: &str, rarity: Option<Rarity>) {
    let row = Node {
        align_items: AlignItems::Center,
        column_gap: px(sizes::SPACE_S),
        ..default()
    };
    c.spawn((row, Pickable::IGNORE)).with_children(|c| {
        c.spawn(centered(label.to_owned(), theme::NOTE, theme::MUTED));
        if let Some(r) = rarity {
            card::pip_row(c, r);
        }
    });
}

/// The boss's pieces: pick one, or none.
pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    let Some(view) = GearOfferView::of(&f.session) else {
        return;
    };
    scene::behind(c, &view.scene);
    frame::bar_strip(c);
    frame::heading(c, &view.title, &view.line);
    frame::column(c).with_children(|c| {
        let row = Node {
            align_items: AlignItems::Stretch,
            column_gap: px(24.0),
            ..default()
        };
        c.spawn((row, Pickable::IGNORE)).with_children(|c| {
            for (i, piece) in view.offer.iter().enumerate() {
                let go = Go::Run(RunGo::Found(i));
                let t = Tile {
                    label: Some(&piece.slot),
                    icon: piece.icon,
                    piece: Some(piece),
                    empty: "",
                    chosen: f.chosen(go),
                    go: Some(go),
                    width: WIDTH,
                    set: true,
                    picture: true,
                };
                tile(c, icons, t);
            }
        });
    });
    frame::run_bar(c, f, icons);
    frame::look_at_board(c, f);
    let take = view
        .take
        .map(|label| (label, Target::Screen(Go::Run(RunGo::Take))));
    frame::action_bar(c, f, icons, Target::Screen(Go::Over(OverGo::RunMenu)), take);
}
