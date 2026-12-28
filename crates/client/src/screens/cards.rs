//! The card lists of the run screens: an offer, the run's deck. On a phone, whole 3:4 cards in a
//! grid (scrollable for the deck); a long press reads a card in the detail box, not shrunk under it.

use super::{column, detail_box, fit_detail, frame};
use crate::input::Clickable;
use crate::input::scroll::{self, Memory};
use crate::layout::cards::{DECK, PHONE_GRID, PHONE_PER_ROW, detail};
use crate::look::card;
use crate::look::card_face;
use crate::look::hit_box;
use crate::look::icons::Icons;
use crate::look::terms;
use crate::look::theme::{self, centered, text};
use crate::place;
use crate::state::Fight;
use crate::target::{Go, NavGo, OverGo, RunGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::CardId;
use presenter::text::{CardVerb, Stop};
use presenter::view::{CardAbout, CardView, DeckPick, OfferCard, StopView};

const COLUMN: f32 = 340.0;
const CARD: Vec2 = Vec2::new(200.0, 270.0);

const PER_ROW: usize = 8;
/// A deck card on a wide screen, 3:4 as the artwork.
const DECK_CARD: Vec2 = Vec2::new(135.0, 180.0);

/// Room kept around the phone's cards inside the grid: their shadow and edge glow stay visible.
const MARGIN: f32 = 10.0;

/// What a card list is drawn from.
#[derive(Clone, Copy)]
pub struct Shown<'a> {
    pub f: &'a Fight,
    pub icons: &'a Icons,
}

/// `go`: what a click on a slot does.
pub fn draw_offer(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    offer: &[OfferCard],
    go: impl Fn(usize, CardId) -> Go,
) {
    let layout = f.layout;
    if layout.compact() {
        offer_phone(c, f, icons, offer, go);
        fit_detail(detail_box(c, layout), detail(layout, false));
        return;
    }
    let screen = layout.screen().x;
    // Narrower columns for an offer longer than usual (`MoreOffered`).
    let step = COLUMN.min(screen / offer.len().max(1) as f32);
    let (top, under) = (220.0, (520.0, 900.0));
    let left = (screen - step * offer.len() as f32) / 2.0;
    for (i, offered) in offer.iter().enumerate() {
        let (id, view) = (offered.id, &offered.view);
        let x = left + step * (i as f32 + 0.5);
        let min = Vec2::new(x - CARD.x / 2.0, top);
        let r = Rect::from_corners(min, min + CARD);
        face(c, f, icons, view, (r, go(i, id)));
        super::challenge::watch::mark(c, f, r, f.session.flow.picked().contains(&i));
        let half = step / 2.0 - 16.0;
        let mut words = c.spawn(column(Rect::new(x - half, under.0, x + half, under.1)));
        // Room for the rounding of the words' edges: at a window scale below 1, a text as wide as its column
        // can be rounded out of it, and `Shrink` would then take its size down to the smallest.
        words
            .entry::<Node>()
            .and_modify(|mut n| n.padding = UiRect::horizontal(px(2.0)));
        words.with_children(|c| {
            let about = &offered.about;
            let rarity = about.rarity;
            c.spawn(centered(
                about.name.clone(),
                theme::BODY,
                theme::rarity_color(rarity),
            ));
            card::rarity_line(c, f, rarity);
            c.spawn(centered(about.line.clone(), theme::NOTE, theme::MUTED));
            let size = (theme::BODY_S, theme::TEXT);
            terms::rules(c, f.session.voice(), &about.text, false, size);
            if let Some(flavor) = offered.flavor.clone() {
                c.spawn(text(flavor, theme::BODY_S, theme::MUTED));
            }
        });
    }
}

/// A phone's offer: whole 3:4 cards, centered in the grid, five a row at most; a short last row
/// is centered too. A long press reads a card in the detail box.
fn offer_phone(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    offer: &[OfferCard],
    go: impl Fn(usize, CardId) -> Go,
) {
    let area = PHONE_GRID;
    let per_row = offer.len().clamp(1, PHONE_PER_ROW);
    let rows = offer.len().div_ceil(per_row);
    let gap = scroll::GAP;
    let width = ((area.width() - 2.0 * MARGIN - (per_row - 1) as f32 * gap) / per_row as f32)
        .min((area.height() - 2.0 * MARGIN - (rows - 1) as f32 * gap) / rows as f32 * 3.0 / 4.0)
        .min(230.0)
        .floor();
    let size = Vec2::new(width, (width * 4.0 / 3.0).round());
    let block = rows as f32 * size.y + (rows - 1) as f32 * gap;
    let top = area.min.y + (area.height() - block) / 2.0;
    for (i, offered) in offer.iter().enumerate() {
        let (id, view) = (offered.id, &offered.view);
        let (col, row) = (i % per_row, i / per_row);
        let in_row = (offer.len() - row * per_row).min(per_row);
        let row_w = in_row as f32 * size.x + (in_row - 1) as f32 * gap;
        let x = area.min.x + (area.width() - row_w) / 2.0 + col as f32 * (size.x + gap);
        let y = top + row as f32 * (size.y + gap);
        let min = Vec2::new(x, y);
        let r = Rect::from_corners(min, min + size);
        face(c, f, icons, view, (r, go(i, id)));
        super::challenge::watch::mark(c, f, r, f.session.flow.picked().contains(&i));
    }
}

/// One card per name, `go` on a click; on a wide screen the rows overlap when the deck is big.
pub fn draw_deck(
    c: &mut ChildSpawnerCommands,
    on: Shown,
    deck: &[CardView],
    go: impl Fn(CardId) -> Go,
    at: &Memory,
) {
    let Shown { f, icons } = on;
    let layout = f.layout;
    if layout.compact() {
        deck_phone(c, on, deck, go, at);
    } else {
        let per_row = PER_ROW;
        let across = (DECK.width() - DECK_CARD.x) / (per_row as f32 - 1.0);
        let rows = deck.len().div_ceil(per_row);
        let down =
            ((DECK.height() - DECK_CARD.y) / (rows as f32 - 1.0).max(1.0)).min(DECK_CARD.y + 14.0);
        for (i, view) in deck.iter().enumerate() {
            let Some(id) = view.card else { continue };
            let off = Vec2::new((i % per_row) as f32 * across, (i / per_row) as f32 * down);
            let min = DECK.min + off;
            face(
                c,
                f,
                icons,
                view,
                (Rect::from_corners(min, min + DECK_CARD), go(id)),
            );
        }
    }
    fit_detail(detail_box(c, layout), detail(layout, false));
}

/// A phone's deck: whole 3:4 cards in a scrollable grid, five a row. The scroll stays where it was
/// over a redraw; a long press reads a card in the detail box.
fn deck_phone(
    c: &mut ChildSpawnerCommands,
    on: Shown,
    deck: &[CardView],
    go: impl Fn(CardId) -> Go,
    at: &Memory,
) {
    let f = on.f;
    let area = PHONE_GRID;
    let per_row = PHONE_PER_ROW;
    let inner = area.width() - scroll::BAR - scroll::GAP - 2.0 * MARGIN;
    // The whole frame, never cropped: 3:4, the height follows the width.
    let width = ((inner - (per_row - 1) as f32 * scroll::GAP) / per_row as f32).floor();
    let size = Vec2::new(width, (width * 4.0 / 3.0).round());
    let key = scroll::screen_key(f.session.screen);
    let top = if at.0 == key { at.1 } else { 0.0 };
    let view_area = Rect::new(
        area.min.x,
        area.min.y,
        area.max.x - scroll::BAR - scroll::GAP,
        area.max.y,
    );
    let mut list = c.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(scroll::GAP),
            padding: px(MARGIN).all(),
            overflow: Overflow::scroll_y(),
            ..place(view_area)
        },
        ScrollPosition(Vec2::new(0.0, top)),
        scroll::Scrollable,
        Pickable::IGNORE,
    ));
    let list_id = list.id();
    list.with_children(|c| {
        let wrap = Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(scroll::GAP),
            row_gap: px(scroll::GAP),
            flex_shrink: 0.0,
            ..default()
        };
        c.spawn((wrap, Pickable::IGNORE)).with_children(|c| {
            for view in deck {
                let Some(id) = view.card else { continue };
                clickable(c, on, view, (card::flowing(size), size), go(id));
            }
        });
    });
    scroll::bar(c, view_area, list_id);
}

/// The run's deck, to pick the card to remove or swap.
fn draw_pick(c: &mut ChildSpawnerCommands, on: Shown, title: &str, pick: &DeckPick, at: &Memory) {
    let go = |id| match pick.can.contains(&id) {
        true => Go::Run(RunGo::PickCard(id)),
        false => Go::Over(OverGo::Look(id)),
    };
    frame::base(c, on.f);
    frame::heading(c, on.f, title, &pick.hint);
    draw_deck(c, on, &pick.deck, go, at);
}

/// A card to pick at a stop: of the deck, or of the cards offered.
pub fn draw_stop(
    c: &mut ChildSpawnerCommands,
    on: Shown,
    title: &str,
    (card, verb): (&StopView, CardVerb),
    at: &Memory,
) {
    let Shown { f, icons } = on;
    match card {
        StopView::Pick(pick) => draw_pick(c, on, title, pick, at),
        StopView::Offer { line, offer, .. } => {
            frame::base(c, f);
            frame::heading(c, f, title, line);
            draw_offer(c, f, icons, offer, |_, id| Go::Run(RunGo::PickCard(id)));
        }
    }
    bars(c, f, icons, verb);
}

/// The bars of a card picker: the RunBar, Back, and the card to take or remove as the main action.
fn bars(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, verb: CardVerb) {
    frame::run_bar(c, f, icons);
    let name = f.session.flow.card_pick();
    let name = name.map(|id| f.session.voice().card(id));
    let label = f.session.say(Stop::pick(verb, name));
    let main = Some((label, Target::Screen(Go::Run(RunGo::TakeCard))));
    frame::action_bar(c, f, icons, Target::Screen(Go::Nav(NavGo::Back)), main);
}

pub(super) fn face(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    view: &CardView,
    (r, go): (Rect, Go),
) {
    let mut card = clickable(c, Shown { f, icons }, view, (card::frame(r), r.size()), go);
    card.entry::<Node>()
        .and_modify(|mut n| n.border = px(3.0).all());
}

/// The card on `node`, clicked for `go`; picked, it wears its badge.
fn clickable<'a>(
    c: &'a mut ChildSpawnerCommands,
    on: Shown,
    view: &CardView,
    (node, size): (impl Bundle, Vec2),
    go: Go,
) -> EntityCommands<'a> {
    let Shown { f, icons } = on;
    let chosen = !f.session.mirror.watch_pick_shown() && f.chosen(go);
    let mut card = c.spawn((
        node,
        hit_box::Edge(theme::kind_color(view.kind).with_alpha(0.45)),
        Clickable(Target::Screen(go)),
    ));
    card.with_children(|c| {
        card_face::face(c, icons, f.session.voice(), view, (size, f.layout));
        if chosen {
            picked_badge(c, icons, size);
        }
    });
    card
}

pub(super) fn picked_badge(c: &mut ChildSpawnerCommands, icons: &Icons, size: Vec2) {
    let side = (size.x / 5.5).max(20.0);
    c.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: px(-side * 0.35),
            right: px(-side * 0.35),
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
        Pickable::IGNORE,
    ))
    .with_child(icons.node(presenter::Icon::CheckMark, side * 0.65, theme::selected()));
}

/// Name, type (and the card an upgrade replaces), text.
pub fn about(f: &Fight, id: CardId) -> [String; 3] {
    let about = CardAbout::of(&f.session, id);
    [about.name, about.line, about.text]
}
