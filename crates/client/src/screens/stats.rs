//! The traveler's page: a card a stat. A click picks one, the ActionBar places the point; the card that took it
//! swells back into place, with a sound.

use super::gear::{Tile, tile};
use super::{frame, travelers::medal, tree};
use crate::input::Clickable;
use crate::layout::sizes;
use crate::look::hit_box;
use crate::look::icons::Icons;
use crate::look::theme::{self, text};
use crate::motion;
use crate::motion::tween::ease;
use crate::sound::Sound;
use crate::state::Fight;
use crate::target::{Go, NavGo, OverGo, RunGo, Target};
use crate::{Playing, Step};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::{BranchCard, StatCard, StatsView};
use presenter::{Cue, Destination, Screen};

pub(super) const WIDTH: f32 = 440.0;
/// Seconds a card takes to settle once a point is in it, and how much it swells.
const SETTLE: f32 = 0.45;
const SWELL: f32 = 0.12;

/// A card of the page (a stat, or a branch of the tree), by its place.
#[derive(Component)]
pub(super) struct Stat(pub usize);

/// What the cards held while the page is up (the points of each stat, or which branch is in use), for which page,
/// and the card that just gained.
#[derive(Default)]
struct Seen {
    points: Option<(Option<usize>, Vec<i32>)>,
    raised: Option<(usize, f32)>,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, settle.in_set(Step::Draw));
}

/// The page over a stop or a fight, only read.
pub fn read(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    let Some(v) = StatsView::read(&f.session) else {
        return;
    };
    frame::overlay(c, f, icons, Go::Over(OverGo::Traveler));
    page(c, f, icons, &v, false);
    if v.tree.is_none() {
        let go = Target::Screen(Go::Run(RunGo::Tree));
        frame::middle_button(c, icons, (Destination::Branches, &v.tree_button, go));
    }
}

/// The stats, or the branches; `live`: its pieces can be picked.
fn page(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, v: &StatsView, live: bool) {
    frame::column(c).with_children(|c| {
        if let Some(tree) = &v.tree {
            tree::draw(c, v, tree);
            return;
        }
        traveler(c, icons, v);
        c.spawn(text(v.points.clone(), theme::BODY, theme::GLOW));
        let row = Node {
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Stretch,
            align_self: AlignSelf::Stretch,
            column_gap: px(20.0),
            row_gap: px(8.0),
            ..default()
        };
        c.spawn((row, Pickable::IGNORE)).with_children(|c| {
            for (i, stat) in v.stats.iter().enumerate() {
                card(c, (i, WIDTH), stat);
            }
        });
        // With a piece picked, what it changes takes the note's line.
        if v.change.is_none() {
            c.spawn(text(v.note.clone(), theme::BODY_S, theme::MUTED));
        }
        if !v.pieces.is_empty() {
            gear_row(c, f, icons, v, live);
        }
    });
}

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    let Some(v) = StatsView::of(&f.session) else {
        return;
    };
    frame::base(c);
    page(c, f, icons, &v, true);
    frame::run_bar(c, f, icons);
    let place = v.place.map(|words| (words, RunGo::PlacePoint));
    let on_stats = v.tree.is_none();
    let choose = v.tree.and_then(|t| t.choose);
    let choose = choose.map(|words| (words, RunGo::ChooseBranch));
    let wear = v.wear.map(|words| (words, RunGo::ChangeGear));
    let main = choose
        .or(place)
        .or(wear)
        .map(|(words, go)| (words, Target::Screen(Go::Run(go))));
    frame::action_bar(c, f, icons, Target::Screen(Go::Nav(NavGo::Back)), main);
    // The branches have the RunBar's button to the equipped powers.
    if on_stats {
        let tree = Target::Screen(Go::Run(RunGo::Tree));
        frame::middle_button(c, icons, (Destination::Branches, &v.tree_button, tree));
    }
}

/// Who travels: the portrait and the title.
fn traveler(c: &mut ChildSpawnerCommands, icons: &Icons, v: &StatsView) {
    let [r, g, b] = v.tint;
    let head = Node {
        align_items: AlignItems::Center,
        column_gap: px(sizes::SPACE_S),
        ..default()
    };
    c.spawn((head, Pickable::IGNORE)).with_children(|c| {
        let size = 96.0;
        medal(c, icons, v.portrait, size, Color::srgb_u8(r, g, b));
        let size = theme::SCREEN;
        c.spawn(text(v.title.clone(), size, theme::selected()));
    });
}

/// Its name and points, what a point gives, then the steps: those reached stand out.
fn card(c: &mut ChildSpawnerCommands, (i, width): (usize, f32), v: &StatCard) {
    let edge = if v.picked {
        theme::selected()
    } else if v.open {
        theme::GLOW
    } else {
        theme::PANEL_EDGE
    };
    let mut card = c.spawn((
        Stat(i),
        Node {
            width: px(width),
            flex_direction: FlexDirection::Column,
            row_gap: px(6.0),
            padding: px(12.0).all(),
            border: px(3.0).all(),
            border_radius: BorderRadius::all(px(12.0)),
            ..default()
        },
        UiTransform::default(),
        BackgroundColor(theme::PANEL),
        BorderColor::all(edge),
        hit_box::Edge(edge),
    ));
    if v.open {
        card.insert(Clickable(Target::Screen(Go::Run(RunGo::Stat(i)))));
    }
    card.with_children(|c| {
        let head = Node {
            column_gap: px(sizes::SPACE_S),
            ..default()
        };
        c.spawn((head, Pickable::IGNORE)).with_children(|c| {
            c.spawn(text(v.name.clone(), theme::TITLE, theme::TEXT));
            c.spawn(text(v.points.to_string(), theme::TITLE, theme::GLOW));
        });
        c.spawn(text(v.each.clone(), theme::BODY_S, theme::TEXT));
        for (line, reached) in &v.steps {
            let color = if *reached { theme::GLOW } else { theme::MUTED };
            c.spawn(text(line.clone(), theme::BODY_S, color));
        }
    });
}

/// The three slots and the bag, then what the picked piece would change.
fn gear_row(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, v: &StatsView, live: bool) {
    let row = Node {
        flex_wrap: FlexWrap::Wrap,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Stretch,
        align_self: AlignSelf::Stretch,
        column_gap: px(12.0),
        row_gap: px(6.0),
        ..default()
    };
    let empty = f.session.say(presenter::text::Gear::Empty);
    c.spawn((row, Pickable::IGNORE)).with_children(|c| {
        for (i, place) in v.pieces.iter().enumerate() {
            let go = Go::Run(RunGo::Piece(i));
            let t = Tile {
                label: Some(&place.label),
                icon: place.icon,
                piece: place.piece.as_ref(),
                empty: &empty,
                chosen: place.picked,
                go: place.piece.as_ref().filter(|_| live).map(|_| go),
                width: 250.0,
                set: false,
                picture: true,
            };
            tile(c, icons, t);
        }
    });
    if let Some(change) = &v.change {
        c.spawn(text(change.clone(), theme::BODY, theme::selected()));
    }
}

fn settle(
    time: Res<Time>,
    fight: Res<Playing>,
    mut seen: Local<Seen>,
    mut cards: Query<(&Stat, &mut UiTransform)>,
    sound: Option<NonSend<Sound>>,
) {
    if fight.screen() != Some(Screen::Traveler) {
        *seen = Seen::default();
        return;
    }
    let Some(v) = StatsView::of(&fight.session) else {
        return;
    };
    let now: Vec<i32> = match &v.tree {
        Some(t) => {
            let used = |c: &BranchCard| i32::from(c.state.as_ref().is_some_and(|s| s.1));
            t.cards.iter().map(used).collect()
        }
        None => v.stats.iter().map(|s| s.points).collect(),
    };
    let page = v
        .tree
        .as_ref()
        .and_then(|t| t.tabs.iter().position(|x| x.1));
    let before = seen.points.replace((page, now.clone()));
    let before = before.and_then(|(was, b)| (was == page).then_some(b));
    if let Some(i) = before.and_then(|b| (0..now.len()).find(|&i| now[i] > b[i])) {
        seen.raised = Some((i, 0.0));
        if let Some(sound) = sound {
            sound.play(Cue::Summon, fight.loudness());
        }
    }
    let Some((raised, secs)) = seen.raised else {
        return;
    };
    let secs = secs + time.delta_secs();
    seen.raised = (secs < SETTLE).then_some((raised, secs));
    let still = fight.playback.is_instant() || motion::reduced();
    let left = if still {
        0.0
    } else {
        1.0 - ease(secs / SETTLE)
    };
    for (stat, mut transform) in &mut cards {
        let swell = if stat.0 == raised { SWELL * left } else { 0.0 };
        let wanted = UiTransform::from_scale(Vec2::splat(1.0 + swell));
        transform.set_if_neq(wanted);
    }
}
