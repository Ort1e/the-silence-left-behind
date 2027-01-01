//! The screens around a fight: a layer over the board, rebuilt when the session changes.

mod cards;
mod challenge;
mod rest;
pub use challenge::watch::PickTag;
mod binder;
mod binder_pages;
pub(crate) mod book;
mod chest;
pub(crate) mod collection;
mod confirm;
mod credits;
mod deck;
mod error;
mod event;
mod fade;
pub(crate) mod frame;
mod gear;
mod guide;
mod help;
mod inventory;
pub mod map;
mod menu;
mod new_run;
mod notes;
pub(crate) mod options;
mod powers;
mod reset;
mod reward;
mod run_over;
pub(crate) mod scene;
mod setup;
pub mod shelf;
mod shop;
mod spoils;
mod stats;
mod travelers;
mod tree;
mod tutorial;
mod unlocked;
mod upgrade;

pub use confirm::Danger;
pub use error::error_window;
pub use fade::Cover;

use crate::features::{journal, relics, report, route, run_menu};
use crate::input::scroll::Scrollable;
use crate::input::{Hover, PointerAt};
use crate::layout;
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

/// A detail box that is there only while it tells something.
#[derive(Component)]
pub struct Floating;

/// The box that tells about what the pointer is on.
#[derive(Component)]
pub struct Detail;

pub fn plugin(app: &mut App) {
    app.add_plugins((
        fade::plugin,
        book::plugin,
        shelf::plugin,
        unlocked::plugin,
        spoils::plugin,
        stats::plugin,
        options::plugin,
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
            place(Rect::from_corners(Vec2::ZERO, layout::TABLE.screen)),
            GlobalZIndex(z::SCREEN),
        ))
        .with_children(|c| {
            match cover {
                Some(Covering::Report) => report::draw(c, &fight, &icons),
                Some(Covering::Log) => journal::draw(c, &fight, &icons),
                Some(Covering::Relics) => relics::draw(c, &fight, &icons),
                Some(Covering::Traveler) => stats::read(c, &fight, &icons),
                Some(Covering::Deck) => deck::draw(c, &fight, &icons, &scrolled),
                Some(Covering::Screen(Screen::Map)) => map::draw(c, &fight, &icons, &scrolled),
                Some(Covering::Screen(Screen::Inventory)) => inventory::draw(c, &fight, &icons),
                Some(Covering::Screen(Screen::Traveler)) => stats::draw(c, &fight, &icons),
                Some(Covering::Screen(Screen::Reward)) => {
                    reward::draw(c, &fight, &icons, &scrolled)
                }
                Some(Covering::Screen(Screen::Chest)) => chest::draw(c, &fight, &icons),
                Some(Covering::Screen(Screen::Rest)) => rest::draw(c, &fight, &icons, &scrolled),
                Some(Covering::Screen(Screen::Event)) => event::draw(c, &fight, &icons, &scrolled),
                Some(Covering::Screen(Screen::Shop)) => shop::draw(c, &fight, &icons, &scrolled),
                Some(Covering::Screen(Screen::Upgrade)) => upgrade::draw(c, &fight, &icons),
                Some(Covering::Screen(Screen::Gear)) => gear::draw(c, &fight, &icons),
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
                Some(Covering::Options) => options::draw(c, &fight, &icons, &scrolled),
                Some(Covering::Help) => help::draw(c, &fight, &icons),
                Some(Covering::Guide) => guide::draw(c, &fight, &icons, &scrolled),
                Some(Covering::Screen(Screen::Collection)) => {
                    collection::draw(c, &fight, &icons, &scrolled)
                }
                Some(Covering::Screen(Screen::Binder)) => {
                    binder::draw(c, &fight, &icons, &scrolled)
                }
                Some(Covering::Screen(Screen::Powers)) => {
                    powers::draw(c, &fight, &icons, &scrolled)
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
                c.spawn((place(crate::layout::message::line()), Pickable::IGNORE))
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

/// The empty detail box, where the DetailBox part says.
fn detail_box<'a>(c: &'a mut ChildSpawnerCommands) -> EntityCommands<'a> {
    c.spawn((
        Detail,
        crate::look::detail_box::bundle(crate::layout::detail_box::area()),
    ))
}

/// Title, small line and text; the flavor and the rarity if it is a card.
type About = ([String; 3], Option<String>, Option<Rarity>, Option<CardId>);

/// A detail box: what it holds, whether it goes away when it has nothing to say, and whether it
/// scrolls its content (a book page's box: the content keeps its natural height there).
type Told = (
    Entity,
    Option<&'static Children>,
    &'static mut Visibility,
    Has<Floating>,
    Has<Scrollable>,
);

/// The fight and what of it is pointed at.
#[derive(SystemParam)]
struct Pointed<'w> {
    fight: Res<'w, Playing>,
    hover: Res<'w, Hover>,
}

#[expect(clippy::too_many_arguments, reason = "screen system")]
fn detail(
    pointed: Pointed,
    pointer: Res<PointerAt>,
    icons: Res<Icons>,
    mut commands: Commands,
    mut boxes: Query<Told, With<Detail>>,
    books: Query<(&ComputedNode, &UiGlobalTransform), With<book::Book>>,
    mut shown: Local<Option<About>>,
) {
    let Pointed { fight, hover } = pointed;
    let wanted = match hover.0.or(fight.picking.pinned()) {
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
    // Over the open book with nothing pointed at, the detail stays: it is what gets scrolled.
    let over_book = pointer.0.is_some_and(|at| {
        books
            .iter()
            .any(|(n, g)| crate::input::scroll::rect(n, g).contains(at))
    });
    for (e, children, mut visibility, floating, scrolling) in &mut boxes {
        // A new box is empty.
        let empty = children.is_none_or(|c| c.is_empty());
        if floating {
            let there = match wanted {
                Some(_) => Visibility::Inherited,
                None => Visibility::Hidden,
            };
            visibility.set_if_neq(there);
        }
        if wanted.is_none() && over_book && !floating {
            continue;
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
                let voice = fight.session.voice();
                if let Some(id) = id {
                    // A card: whole, then its text; the name and numbers are on it.
                    let view = view::card_view(&fight.session, *id);
                    c.spawn(big::holder(scrolling)).with_children(|c| {
                        big::spawn(c, &icons, voice, &view);
                        c.spawn(big::words()).with_children(|c| {
                            let said = big::Said {
                                kind: line,
                                stats: None,
                                body,
                                effects: None,
                                flavor: flavor.as_deref(),
                                enemy: fight.session.content.cards.get(*id).enemy,
                                listed: fight.controller && fight.picking.pinned().is_some(),
                            };
                            big::said(c, voice, said);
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
        Go::Run(RunGo::Shelf(i)) => shop::card_on(s, i),
        Go::Run(RunGo::EventChoice(i)) => event::named_card(f, i),
        Go::Setup(SetupGo::AddCard(i)) => s.content.cards.find(&s.setup.rewards.get(i)?.0.id),
        _ => None,
    }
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
        // A node left hovered has nothing to tell once the map is gone.
        Go::Run(RunGo::Node(n)) if f.session.screen == Screen::Map => map::about(f, n),
        Go::Over(OverGo::Look(c)) | Go::Run(RunGo::PickCard(c)) => Some(cards::about(f, c)),
        Go::Run(RunGo::Reward(_) | RunGo::Upgrade(_)) => card_of(f, go).map(|c| cards::about(f, c)),
        Go::Run(RunGo::Shelf(i)) => shop::about(f, i),
        Go::Run(RunGo::EventChoice(i)) => event::named_card(f, i).map(|c| cards::about(f, c)),
        Go::Nav(NavGo::Entry(i)) if f.session.screen == Screen::Binder => {
            view::BinderView::of(&f.session).about(i)
        }
        Go::Nav(NavGo::Entry(i)) if f.session.screen == Screen::Powers => powers::about(f, i),
        go => setup::about(f, go),
    }
}
