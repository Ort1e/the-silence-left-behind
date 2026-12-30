//! The fixed parts of the HUD: the enemy bar, the player's bar and power, the buttons on the side.

use super::{LifeFill, Line, PowerBox, Preview, PreviewBar};
use crate::input::Clickable;
use crate::input::scroll::{self, Scrollable, Unremembered};
use crate::layout;
use crate::layout::run_bar::{self, Info};
use crate::layout::sizes;
use crate::look::button::button_node;
use crate::look::card;
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::shrink::Shrink;
use crate::look::theme::{self, text};
use crate::look::z;
use crate::screens::frame;
use crate::target::{Go, RunGo, Target, Watch};
use crate::{Playing, place};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Icon;
use presenter::view::RunBarView;
use presenter::{Lang, Who};

/// A root of the HUD.
#[derive(Component)]
pub(super) struct Hud;

/// The player's own buttons: Next, Skip, End turn and the rest.
#[derive(Component)]
pub(super) struct SideButtons;

pub(super) fn spawn(mut commands: Commands, icons: Res<Icons>) {
    commands.spawn((Hud, frame::FightBar, Node::default(), Pickable::IGNORE));
    player_bar(&mut commands, &icons);
    side_buttons(&mut commands);
    preview_panel(&mut commands);
}

/// The pointed card's panel, which scrolls when its text is long, and its bar.
fn preview_panel(commands: &mut Commands) {
    let area = layout::TABLE.preview;
    let panel = commands.spawn((
        Hud,
        Preview,
        Scrollable,
        Unremembered,
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(10.0),
            padding: px(16.0).all(),
            overflow: Overflow::scroll_y(),
            ..panel::node(area)
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_EDGE),
        GlobalZIndex(z::PREVIEW),
        Visibility::Hidden,
        Pickable::IGNORE,
    ));
    let panel = panel.id();
    // Inside the panel's right edge, in its padding.
    let right = area.max.x - scroll::BAR - scroll::GAP - 2.0;
    let beside = Rect::new(area.min.x, area.min.y + 8.0, right, area.max.y - 8.0);
    commands
        .spawn((
            Hud,
            PreviewBar,
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            GlobalZIndex(z::PREVIEW),
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .with_children(|c| scroll::bar(c, beside, panel));
}

/// What the RunBar of a fight says that its live parts don't: written again when it changes.
#[derive(PartialEq)]
pub(super) struct Said {
    lang: Lang,
    /// The floor and the Traveler button, in a run.
    run: Option<[String; 2]>,
    /// The acts of a boss.
    notches: Vec<u32>,
}

/// The RunBar on top; the enemy's slot is filled here, with the parts that follow the fight. The fight's parts are
/// there from the start of the game, on the menu: each fight, in a run or not, needs its own bar.
pub(super) fn run_bar(
    mut commands: Commands,
    playing: Res<Playing>,
    icons: Res<Icons>,
    root: Single<Entity, With<frame::FightBar>>,
    mut said: Local<Option<Said>>,
) {
    let f = &playing.0;
    let table = f.session.bout.table();
    let now = Said {
        lang: f.session.lang(),
        run: RunBarView::of(&f.session).map(|r| [r.floor, r.traveler]),
        notches: table.map(|g| g.act_notches()).unwrap_or_default(),
    };
    if said.as_ref() == Some(&now) {
        return;
    }
    let mut root = commands.entity(*root);
    root.despawn_related::<Children>();
    root.with_children(|c| {
        frame::fight_bar(c, f, &icons);
        enemy_slot(c, &icons, &now.notches);
    });
    *said = Some(now);
}

fn life_bar(
    c: &mut ChildSpawnerCommands,
    icons: &Icons,
    (who, color): (Who, Color),
    (width, height, size): (f32, f32, f32),
    notches: &[u32],
) {
    c.spawn((
        Node {
            width: px(width),
            height: px(height),
            flex_shrink: 0.0,
            border_radius: BorderRadius::all(px(height / 2.0)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: px(8.0),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        Clickable(Target::Life(who)),
    ))
    .with_children(|c| {
        c.spawn((
            LifeFill(who),
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(0.0),
                bottom: px(0.0),
                width: percent(100.0),
                border_radius: BorderRadius::all(px(height / 2.0)),
                ..default()
            },
            BackgroundColor(color.with_alpha(0.55)),
            Pickable::IGNORE,
        ));
        // A boss's acts: the life at which the next one begins.
        for &pct in notches {
            c.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(pct as f32),
                    top: px(0.0),
                    bottom: px(0.0),
                    width: px(2.0),
                    ..default()
                },
                BackgroundColor(theme::TEXT.with_alpha(0.8)),
                Pickable::IGNORE,
            ));
        }
        c.spawn(icons.node(Icon::Hearts, size, theme::TEXT));
        c.spawn((Line::Life(who), text("", size, theme::TEXT)));
    });
}

/// A button of the HUD, as tall as `height` says.
/// The button that leaves a "Show me", among the fight's own (`hud::stop_button` adds it then).
pub(super) fn stop(c: &mut ChildSpawnerCommands) {
    let target = Target::Screen(Go::Watch(Watch::Stop));
    let node = Node::default();
    let id = fixed(c, target, Line::Stop, node, theme::BODY);
    c.commands().entity(id).insert(super::StopButton);
}

fn fixed(
    c: &mut ChildSpawnerCommands,
    target: Target,
    line: Line,
    node: Node,
    size: f32,
) -> Entity {
    let color = match line {
        Line::Speed | Line::Answers => theme::MUTED,
        _ => theme::TEXT,
    };
    let mut e = c.spawn(button_node(target));
    e.entry::<Node>().and_modify(move |mut n| {
        n.width = node.width;
        n.min_height = node.min_height;
        if node.padding != UiRect::DEFAULT {
            n.padding = node.padding;
        }
    });
    e.with_child((line, text("", size, color)));
    e.id()
}

/// The enemy's slot of the RunBar: its name and whose turn it is above its life.
fn enemy_slot(c: &mut ChildSpawnerCommands, icons: &Icons, notches: &[u32]) {
    let slot = run_bar::info(Info::Enemy);
    let node = Node {
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        row_gap: px(2.0),
        padding: UiRect::horizontal(px(sizes::SPACE_S)),
        overflow: Overflow::clip(),
        ..place(slot)
    };
    let size = theme::LABEL;
    c.spawn((node, Shrink, Pickable::IGNORE))
        .with_children(|c| {
            c.spawn((
                Node {
                    column_gap: px(sizes::SPACE_M),
                    align_items: AlignItems::Baseline,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|c| {
                c.spawn((
                    Line::EnemyName,
                    text("", size, theme::ENEMY),
                    TextLayout::no_wrap(),
                ));
                c.spawn((
                    Line::EnemyTurn,
                    text("", size - 1.0, theme::MUTED),
                    TextLayout::no_wrap(),
                ));
                // The piece the enemy wears, on the name's line: the slot has no third one.
                super::relics::spawn_row(c, Who::Enemy);
            });
            let bar = (slot.width() - 2.0 * sizes::SPACE_S, 24.0, 17.0);
            life_bar(c, icons, (Who::Enemy, theme::ENEMY), bar, notches);
        });
}

fn player_bar(commands: &mut Commands, icons: &Icons) {
    commands
        .spawn((
            Hud,
            Shrink,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(10.0),
                ..place(layout::TABLE.player_bar)
            },
            Pickable::IGNORE,
        ))
        .with_children(|c| {
            let you = theme::TITLE;
            c.spawn((Line::You, text("", you, theme::player())));
            let size = (330.0, 34.0, 20.0);
            life_bar(c, icons, (Who::Player, theme::player()), size, &[]);
            c.spawn((Line::Fatigue, text("", theme::NOTE, theme::error())));
            c.spawn((
                Line::Seed,
                crate::export::SeedLine,
                text("", theme::SMALL, theme::MUTED),
            ));
            c.spawn((
                PowerBox,
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4.0),
                    padding: px(10.0).all(),
                    border: px(theme::EDGE).all(),
                    border_radius: BorderRadius::all(px(theme::RADIUS_PANEL)),
                    ..default()
                },
                BackgroundColor(theme::PANEL),
                BorderColor::all(theme::PANEL_EDGE),
                card::shadow(None),
                Clickable(Target::Power),
            ))
            .with_children(|c| {
                c.spawn((Line::PowerName, text("", theme::BODY, theme::TEXT)));
                c.spawn((Line::Energy, text("", theme::NOTE, theme::energy())));
                c.spawn((Line::PowerText, text("", theme::NOTE, theme::MUTED)));
            });
            super::relics::spawn_row(c, presenter::Who::Player);
        });
}

fn side_buttons(commands: &mut Commands) {
    // Two lines when they are many: End turn, the last, ends the lower one.
    let wide = Node {
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Center,
        align_content: AlignContent::Center,
        justify_content: JustifyContent::End,
        column_gap: px(8.0),
        row_gap: px(8.0),
        ..place(layout::TABLE.side_buttons)
    };
    commands
        .spawn((Hud, SideButtons, Shrink, wide, Pickable::IGNORE))
        .with_children(|c| {
            for (target, line, size) in [
                (Target::Next, Line::Next, theme::BODY),
                (Target::Skip, Line::Skip, theme::BODY),
                (Target::Speed, Line::Speed, theme::SMALL),
                (Target::Answers, Line::Answers, theme::SMALL),
                (
                    Target::Screen(Go::Run(RunGo::ChangePowers)),
                    Line::ChangePowers,
                    theme::SMALL,
                ),
                (Target::EndTurn, Line::EndTurn, theme::TITLE),
            ] {
                let _ = fixed(c, target, line, Node::default(), size);
            }
        });
}
