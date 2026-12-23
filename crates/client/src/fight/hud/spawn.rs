//! The fixed parts of the HUD: the enemy bar, the player's bar and power, the buttons on the side. A
//! phone has bigger buttons in a grid, with Cancel and Log among them.

use super::{LifeFill, Line, PowerBox, Preview};
use crate::input::Clickable;
use crate::layout::Layout;
use crate::layout::run_bar::{self, Info};
use crate::layout::sizes;
use crate::look::button::button_node;
use crate::look::card;
use crate::look::icons::Icons;
use crate::look::shrink::Shrink;
use crate::look::theme::{self, text};
use crate::look::z;
use crate::screens::frame;
use crate::target::{Go, OverGo, RunGo, Target, Watch};
use crate::{Playing, fight, place};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Icon;
use presenter::Who;

/// A root of the HUD.
#[derive(Component)]
pub(super) struct Hud;

/// The player's own buttons: Next, Skip, End turn and the rest.
#[derive(Component)]
pub(super) struct SideButtons;

pub(super) fn spawn(
    mut commands: Commands,
    playing: Res<Playing>,
    icons: Res<Icons>,
    old: Query<Entity, With<Hud>>,
) {
    fight::clear(&mut commands, &old);
    let layout = playing.layout;
    run_bar(&mut commands, &playing, &icons);
    player_bar(&mut commands, &icons, layout);
    side_buttons(&mut commands, layout);
    commands.spawn((
        Hud,
        Preview,
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(layout.pick(10.0, 6.0)),
            padding: px(layout.pick(16.0, 12.0)).all(),
            border: px(theme::EDGE).all(),
            border_radius: BorderRadius::all(px(theme::RADIUS_PANEL)),
            overflow: Overflow::clip(),
            ..place(layout.preview(false))
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_EDGE),
        GlobalZIndex(layout.pick(z::PREVIEW_WIDE, z::PREVIEW_PHONE)),
        Visibility::Hidden,
        Pickable::IGNORE,
    ));
}

/// The RunBar on top; the enemy's slot is filled here, with the parts that follow the fight.
fn run_bar(commands: &mut Commands, playing: &Playing, icons: &Icons) {
    let f = &playing.0;
    commands
        .spawn((Hud, frame::FightBar, Node::default(), Pickable::IGNORE))
        .with_children(|c| {
            frame::fight_bar(c, f, icons);
            let notches = f
                .session
                .bout
                .table()
                .map(|g| g.act_notches())
                .unwrap_or_default();
            enemy_slot(c, icons, f.layout, &notches);
        });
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

/// A button of the HUD, as tall as `height` says (a bar's buttons don't get a phone's usual one).
/// The button that leaves a "Show me", among the fight's own (`hud::stop_button` adds it then).
pub(super) fn stop(c: &mut ChildSpawnerCommands, layout: Layout) {
    let target = Target::Screen(Go::Watch(Watch::Stop));
    let width = layout.table().side_buttons.width();
    let node = match layout.compact() {
        true => Node {
            width: px((width - GAP) / 2.0),
            min_height: px(44.0),
            ..default()
        },
        false => Node::default(),
    };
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
fn enemy_slot(c: &mut ChildSpawnerCommands, icons: &Icons, layout: Layout, notches: &[u32]) {
    let slot = run_bar::info(layout, Info::Enemy);
    let node = Node {
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        row_gap: px(2.0),
        padding: UiRect::horizontal(px(sizes::SPACE_S)),
        overflow: Overflow::clip(),
        ..place(slot)
    };
    let size = layout.pick(theme::LABEL, theme::TINY);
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
            });
            let bar = layout.pick(
                (slot.width() - 2.0 * sizes::SPACE_S, 24.0, 17.0),
                (slot.width() - 2.0 * sizes::SPACE_S, 20.0, 14.0),
            );
            life_bar(c, icons, (Who::Enemy, theme::ENEMY), bar, notches);
        });
}

fn player_bar(commands: &mut Commands, icons: &Icons, layout: Layout) {
    commands
        .spawn((
            Hud,
            Shrink,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(layout.pick(10.0, 6.0)),
                ..place(layout.table().player_bar)
            },
            Pickable::IGNORE,
        ))
        .with_children(|c| {
            let you = layout.pick(theme::TITLE, theme::BODY);
            c.spawn((Line::You, text("", you, theme::player())));
            let size = layout.pick((330.0, 34.0, 20.0), (250.0, 32.0, 20.0));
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
                    padding: px(layout.pick(10.0, 8.0)).all(),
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
            super::relics::spawn_row(c);
        });
}

fn side_buttons(commands: &mut Commands, layout: Layout) {
    // Two lines when they are many: End turn, the last, ends the lower one.
    let wide = Node {
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Center,
        align_content: AlignContent::Center,
        justify_content: JustifyContent::End,
        column_gap: px(8.0),
        row_gap: px(8.0),
        ..place(layout.table().side_buttons)
    };
    let grid = Node {
        flex_wrap: FlexWrap::Wrap,
        align_content: AlignContent::FlexStart,
        row_gap: px(GAP),
        column_gap: px(GAP),
        ..place(layout.table().side_buttons)
    };
    commands
        .spawn((
            Hud,
            SideButtons,
            Shrink,
            layout.pick(wide, grid),
            Pickable::IGNORE,
        ))
        .with_children(|c| {
            if layout.compact() {
                phone_buttons(c, layout.table().side_buttons.width());
                return;
            }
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

/// Between two buttons of a phone's grid.
const GAP: f32 = 4.0;

/// Two a row, End turn alone under them, as wide as both.
fn phone_buttons(c: &mut ChildSpawnerCommands, width: f32) {
    let half = (width - GAP) / 2.0;
    // The answers' label is the longer one: it gets more of the row, so it fits on one line.
    let (pace, answers) = ((width - GAP) * 0.44, (width - GAP) * 0.56);
    // Their labels are long for half a row: a thin padding keeps them on one line.
    let thin = UiRect::axes(px(4.0), px(4.0));
    for (target, line, size, w) in [
        (Target::Next, Line::Next, theme::BODY, half),
        (Target::Skip, Line::Skip, theme::BODY, half),
        (Target::Cancel, Line::Cancel, theme::BODY, half),
        (
            Target::Screen(Go::Over(OverGo::Log)),
            Line::Log,
            theme::BODY,
            half,
        ),
        (Target::Speed, Line::Speed, theme::NOTE, pace),
        (Target::Answers, Line::Answers, theme::NOTE, answers),
        (
            Target::Screen(Go::Run(RunGo::ChangePowers)),
            Line::ChangePowers,
            theme::NOTE,
            width,
        ),
        (Target::EndTurn, Line::EndTurn, theme::TITLE, width),
    ] {
        let node = Node {
            width: px(w),
            min_height: px(match target {
                Target::Speed | Target::Answers | Target::Screen(Go::Run(RunGo::ChangePowers)) => {
                    34.0
                }
                Target::EndTurn => 52.0,
                _ => 44.0,
            }),
            padding: match target {
                Target::Speed | Target::Answers => thin,
                _ => UiRect::DEFAULT,
            },
            ..default()
        };
        let _ = fixed(c, target, line, node, size);
    }
}
