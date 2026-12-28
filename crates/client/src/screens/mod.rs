//! The screens around a fight: a layer over the board, rebuilt when the session changes.

mod cards;
mod challenge;
mod rest;
pub use challenge::watch::PickTag;
mod chest;
mod collection;
mod confirm;
mod credits;
mod deck;
mod error;
mod event;
mod fade;
pub(crate) mod frame;
mod guide;
mod help;
mod hint;
mod inventory;
pub mod map;
mod menu;
mod new_run;
mod notes;
pub(crate) mod options;
mod reset;
mod reward;
mod run_over;
pub(crate) mod scene;
mod setup;
mod shop;
mod tutorial;
mod upgrade;

pub use confirm::Danger;
pub use error::error_window;
pub use fade::Cover;

use crate::features::{journal, relics, report, route, run_menu};
use crate::input::{Hover, PointerAt};
use crate::layout::Layout;
use crate::look::card_big as big;
use crate::look::icons::Icons;
use crate::look::terms;
use crate::look::theme::{self, text};
use crate::look::z;
use crate::look::{card, detail_box};
use crate::state::{Covering, Fight};
use crate::target::{Go, NavGo, OverGo, RunGo, SetupGo, Target};
use crate::{Draw, Playing, changed, place};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use presenter::Screen;
use presenter::view;
use presenter::{CardId, Rarity};

#[cfg(test)]
pub use event::Choice as EventChoiceCard;

/// The root of the screen shown.
#[derive(Component)]
pub struct Layer;

/// A detail box that is there only while it tells something, on the wide screen too.
#[derive(Component)]
pub struct Floating;

/// The box that tells about what the pointer is on.
#[derive(Component)]
pub struct Detail;

/// A phone's detail box over the screen goes to the side away from the finger: its left edge when the
/// pointer is on the right half, and when it is on the left.
#[derive(Component, Clone, Copy)]
pub struct Sides {
    pub left: f32,
    pub right: f32,
}

impl Sides {
    /// The DetailBox part's two places.
    fn of(l: Layout) -> Sides {
        let left = |on_left| crate::layout::detail_box::area(l, on_left).min.x;
        Sides {
            left: left(false),
            right: left(true),
        }
    }
}

pub fn plugin(app: &mut App) {
    app.add_plugins((
        fade::plugin,
        options::plugin,
        hint::plugin,
        run_menu::plugin,
        confirm::plugin,
        challenge::plugin,
        event::plugin,
    ))
    .add_systems(
        Update,
        (
            draw.run_if(changed),
            crate::look::hit_box::edges,
            detail,
            float,
            map::nodes::beat,
        )
            .chain()
            .in_set(Draw::Screens),
    );
}

fn draw(
    fight: Res<Playing>,
    icons: Res<Icons>,
    scrolled: Res<crate::input::scroll::Memory>,
    mut commands: Commands,
    old: Query<Entity, With<Layer>>,
) {
    for e in &old {
        commands.entity(e).despawn();
    }
    let cover = fight.cover();
    if cover == Some(Covering::Board) || cover.is_none() && !fight.broken() {
        return;
    }
    commands
        .spawn((
            Layer,
            place(Rect::from_corners(Vec2::ZERO, fight.layout.screen())),
            GlobalZIndex(z::SCREEN),
        ))
        .with_children(|c| {
            match cover {
                Some(Covering::Report) => report::draw(c, &fight, &icons),
                Some(Covering::Log) => journal::draw(c, &fight, &icons),
                Some(Covering::Relics) => relics::draw(c, &fight, &icons),
                Some(Covering::Deck) => deck::draw(c, &fight, &icons, &scrolled),
                Some(Covering::Screen(Screen::Map)) => map::draw(c, &fight, &icons, &scrolled),
                Some(Covering::Screen(Screen::Inventory)) => inventory::draw(c, &fight, &icons),
                Some(Covering::Screen(Screen::Reward)) => {
                    reward::draw(c, &fight, &icons, &scrolled)
                }
                Some(Covering::Screen(Screen::Chest)) => chest::draw(c, &fight, &icons),
                Some(Covering::Screen(Screen::Rest)) => rest::draw(c, &fight, &icons, &scrolled),
                Some(Covering::Screen(Screen::Event)) => event::draw(c, &fight, &icons, &scrolled),
                Some(Covering::Screen(Screen::Shop)) => shop::draw(c, &fight, &icons, &scrolled),
                Some(Covering::Screen(Screen::Upgrade)) => upgrade::draw(c, &fight, &icons),
                Some(Covering::Screen(Screen::RunOver)) => run_over::draw(c, &fight, &icons),
                Some(Covering::Screen(Screen::Menu)) => menu::draw(c, &fight, &icons),
                Some(Covering::Screen(Screen::NewRun)) => new_run::draw(c, &fight, &icons),
                Some(Covering::Screen(Screen::TutorialOffer)) => tutorial::draw(c, &fight),
                Some(Covering::Screen(Screen::ChallengeOver)) => challenge::over::draw(c, &fight),
                Some(Covering::Screen(Screen::Route)) => route::draw(c, &fight, &icons),
                Some(Covering::Screen(Screen::ChallengeRecords)) => {
                    challenge::records::draw(c, &fight, &icons)
                }
                Some(Covering::Screen(Screen::ResetChallenge)) => {
                    challenge::records::reset(c, &fight)
                }
                Some(Covering::Screen(Screen::ResetProgress)) => reset::draw(c, &fight),
                Some(Covering::Screen(Screen::Setup)) => setup::draw(c, &fight, &icons),
                Some(Covering::Screen(Screen::Options)) => {
                    options::draw(c, &fight, &icons, &scrolled)
                }
                Some(Covering::Screen(Screen::Help)) => help::draw(c, &fight, &icons),
                Some(Covering::Screen(Screen::Guide)) => guide::draw(c, &fight, &icons, &scrolled),
                Some(Covering::Screen(Screen::Collection)) => {
                    collection::draw(c, &fight, &icons, &scrolled)
                }
                Some(Covering::Screen(Screen::Notes)) => notes::draw(c, &fight, &icons, &scrolled),
                Some(Covering::Screen(Screen::Credits)) => credits::draw(c, &fight, &icons),
                _ => error::draw(c, &fight),
            }
            let report = cover == Some(Covering::Report);
            if let Some(e) = fight
                .error()
                .filter(|_| fight.screen().is_some() && !report)
            {
                c.spawn((
                    place(crate::layout::message::line(fight.layout)),
                    Pickable::IGNORE,
                ))
                .with_child(text(e.clone(), theme::BODY, theme::error()));
            }
        });
}

/// A column in the middle of the screen.
fn column(r: Rect) -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(18.0),
            ..place(r)
        },
        Pickable::IGNORE,
        crate::look::shrink::Shrink,
    )
}

/// The empty detail box, where the DetailBox part says; a phone's goes to the side away from the finger.
fn detail_box<'a>(c: &'a mut ChildSpawnerCommands, l: Layout) -> EntityCommands<'a> {
    let mut e = c.spawn((
        Detail,
        crate::look::detail_box::bundle(crate::layout::detail_box::area(l, false)),
    ));
    if l.compact() {
        e.insert(Sides::of(l));
    }
    e
}

/// Gives a `detail_box` the top and height of `r`; `Sides` still moves it across.
fn fit_detail(mut e: EntityCommands, r: Rect) {
    e.entry::<Node>().and_modify(move |mut n| {
        n.top = px(r.min.y);
        n.height = px(r.height());
    });
}

fn float(pointer: Res<PointerAt>, fight: Res<Playing>, mut sides: Query<(&Sides, &mut Node)>) {
    let Some(at) = pointer.0 else { return };
    if fight.picking.pinned().is_some() {
        return;
    }
    let on_left = at.x < fight.layout.screen().x / 2.0;
    for (side, mut node) in &mut sides {
        let left = px(if on_left { side.right } else { side.left });
        if node.left != left {
            node.left = left;
        }
    }
}

/// Title, small line and text; the flavor and the rarity if it is a card.
type About = ([String; 3], Option<String>, Option<Rarity>, Option<CardId>);

/// A detail box: what it holds, and whether it goes away when it has nothing to say.
type Told = (
    Entity,
    Option<&'static Children>,
    &'static mut Visibility,
    Has<Floating>,
);

/// The fight and what of it is pointed at.
#[derive(SystemParam)]
struct Pointed<'w> {
    fight: Res<'w, Playing>,
    hover: Res<'w, Hover>,
}

fn detail(
    pointed: Pointed,
    icons: Res<Icons>,
    mut commands: Commands,
    mut boxes: Query<Told, With<Detail>>,
    mut shown: Local<Option<About>>,
) {
    let Pointed { fight, hover } = pointed;
    let wanted = match fight.picking.pinned().or(hover.0) {
        Some(Target::Screen(go)) => about(&fight, go).map(|x| {
            (
                x,
                flavor(&fight, go),
                rarity(&fight, go),
                card_of(&fight, go),
            )
        }),
        _ => None,
    };
    for (e, children, mut visibility, floating) in &mut boxes {
        // A new box is empty.
        let empty = children.is_none_or(|c| c.is_empty());
        // A phone's floats over the screen: there only while it tells something.
        if fight.layout.compact() || floating {
            let there = match wanted {
                Some(_) => Visibility::Inherited,
                None => Visibility::Hidden,
            };
            visibility.set_if_neq(there);
        }
        if *shown == wanted && empty == wanted.is_none() {
            continue;
        }
        commands
            .entity(e)
            .despawn_related::<Children>()
            .with_children(|c| {
                let Some(([title, line, body], flavor, rarity, id)) = &wanted else {
                    return;
                };
                let (l, voice) = (fight.layout, fight.session.voice());
                if let Some(id) = id {
                    // A card: whole, then its text; the name and numbers are on it.
                    let view = view::card_view(&fight.session, *id);
                    c.spawn(big::holder(l)).with_children(|c| {
                        big::spawn(c, &icons, voice, &view, l);
                        c.spawn(big::words()).with_children(|c| {
                            c.spawn(text(line.clone(), theme::NOTE, theme::MUTED));
                            let enemy = fight.session.content.cards.get(*id).enemy;
                            let size = (theme::BODY_S, theme::TEXT);
                            terms::rules(c, voice, body, enemy, size);
                            if fight.controller && fight.picking.pinned().is_some() {
                                terms::listed(c, voice, &[body], enemy);
                            }
                            if let Some(flavor) = flavor {
                                c.spawn(text(flavor.clone(), theme::NOTE, theme::MUTED));
                            }
                        });
                    });
                    return;
                }
                let color = theme::rarity_color(*rarity);
                c.spawn(text(title.clone(), theme::TITLE, color));
                card::rarity_line(c, &fight, *rarity);
                c.spawn(text(line.clone(), theme::NOTE, theme::MUTED));
                terms::rules(c, voice, body, false, (theme::BODY, theme::TEXT));
                if let Some(flavor) = flavor {
                    c.spawn(text(flavor.clone(), theme::BODY, theme::MUTED));
                }
            });
    }
    if *shown != wanted {
        *shown = wanted;
    }
}

/// The card it is about.
fn card_of(f: &Fight, go: Go) -> Option<CardId> {
    let s = &f.session;
    match go {
        Go::Over(OverGo::Look(c)) | Go::Run(RunGo::PickCard(c)) => Some(c),
        Go::Run(RunGo::Reward(i)) => view::RewardView::of(s)?.offer.get(i).map(|c| c.id),
        Go::Run(RunGo::Upgrade(i)) => view::UpgradeView::of(s)?.offer.get(i).map(|c| c.id),
        Go::Run(RunGo::Shelf(i)) => shelf_card(s, i),
        Go::Run(RunGo::EventChoice(i)) => event::named_card(f, i),
        Go::Setup(SetupGo::AddCard(i)) => s.content.cards.find(&s.setup.rewards.get(i)?.0.id),
        _ => None,
    }
}

/// The card on a slot of the Reminder; `None` for the relic.
fn shelf_card(s: &presenter::Session, slot: usize) -> Option<CardId> {
    match view::ShopView::of(s)? {
        view::ShopView::Shelves { cards, .. } => cards.get(slot).map(|c| c.id),
        view::ShopView::Removal { .. } => None,
    }
}

/// A slot of the Reminder: its card, or the relic and its price.
fn about_shelf(f: &Fight, slot: usize) -> Option<[String; 3]> {
    if let Some(card) = shelf_card(&f.session, slot) {
        return Some(cards::about(f, card));
    }
    let view::ShopView::Shelves { relic, items, .. } = view::ShopView::of(&f.session)? else {
        return None;
    };
    let (name, words) = relic?;
    Some([name, items.get(slot)?.price.clone(), words])
}

fn flavor(f: &Fight, go: Go) -> Option<String> {
    f.session.flavor(card_of(f, go)?)
}

fn rarity(f: &Fight, go: Go) -> Option<Rarity> {
    view::CardAbout::of(&f.session, card_of(f, go)?).rarity
}

/// Title, small line, text.
pub fn about(f: &Fight, go: Go) -> Option<[String; 3]> {
    match go {
        // A finger leaves its node hovered: nothing to tell once the map is gone.
        Go::Run(RunGo::Node(n)) if f.session.screen == Screen::Map => map::about(f, n),
        Go::Over(OverGo::Look(c)) | Go::Run(RunGo::PickCard(c)) => Some(cards::about(f, c)),
        // A phone's offer has no text under its cards: read here.
        Go::Run(RunGo::Reward(_) | RunGo::Upgrade(_)) => card_of(f, go).map(|c| cards::about(f, c)),
        Go::Run(RunGo::Shelf(i)) => about_shelf(f, i),
        Go::Run(RunGo::EventChoice(i)) => event::named_card(f, i).map(|c| cards::about(f, c)),
        Go::Nav(NavGo::Entry(i)) => collection::about(f, i),
        go => setup::about(f, go),
    }
}
