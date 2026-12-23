//! The question bar, the verb buttons by the held card, the picker and power panels, the end of
//! the fight. Each is rebuilt only when what it shows changes.

use crate::fight::sync::{Home, Look, Slot};
use crate::input::Clicked;
use crate::layout::Layout;
use crate::look::button::button;
use crate::look::shrink::Shrink;
use crate::look::theme::{self, text};
use crate::look::z;
use crate::state::{Choice, Fight, Prompt, Tone};
use crate::target::Target;
use crate::{Playing, Step, changed, layout, place};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use presenter::Outcome;
use presenter::text::{Ask, Hud};

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Panel {
    Bar,
    Note,
    Verbs,
    Tags,
    Picker,
    Choices,
    End,
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (bar, picker, choices, end)
            .run_if(changed)
            .in_set(Step::Draw),
    )
    // After the cards: it stands by one of them.
    .add_systems(
        PostUpdate,
        (verbs, tags).before(bevy::ui::UiSystems::Layout),
    );
}

fn clear(commands: &mut Commands, panels: &Query<(Entity, &Panel)>, which: Panel) {
    for (e, p) in panels {
        if *p == which {
            commands.entity(e).despawn();
        }
    }
}

fn panel(r: Rect) -> Node {
    Node {
        border: px(theme::EDGE).all(),
        border_radius: BorderRadius::all(px(theme::RADIUS_PANEL)),
        padding: UiRect::axes(px(16.0), px(2.0)),
        ..place(r)
    }
}

fn bar(
    fight: Res<Playing>,
    mut commands: Commands,
    panels: Query<(Entity, &Panel)>,
    mut shown: Local<Option<(Layout, Prompt)>>,
) {
    let p = fight.prompt();
    let layout = fight.layout;
    if shown.as_ref().is_some_and(|(l, s)| *l == layout && *s == p) {
        return;
    }
    clear(&mut commands, &panels, Panel::Bar);
    clear(&mut commands, &panels, Panel::Note);
    spawn_bar(&mut commands, layout, &p);
    *shown = Some((layout, p));
}

/// The bar as it shows `p`.
pub(crate) fn spawn_bar(commands: &mut Commands, layout: Layout, p: &Prompt) {
    let edge = match p.tone {
        Tone::Choose => theme::target(),
        Tone::Quiet if p.buttons.is_empty() => theme::PANEL_EDGE,
        _ => theme::GLOW,
    };
    let room = match p.tone {
        Tone::Answer => layout.answer_bar(),
        _ => layout.prompt_bar(),
    };
    // The words go to the left panel when there is room, the buttons stay in the bar.
    let note = layout.note_bar().filter(|_| !p.text.is_empty());
    let words_aside = note.is_some();
    if let Some(room) = note {
        commands
            .spawn((
                Panel::Note,
                Shrink,
                Node {
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    row_gap: px(10.0),
                    padding: UiRect::all(px(20.0)),
                    overflow: Overflow::clip(),
                    ..panel(room)
                },
                BackgroundColor(theme::PANEL),
                BorderColor::all(edge),
                GlobalZIndex(z::PROMPT_BAR),
                Pickable::IGNORE,
            ))
            .with_children(|c| spawn_words(c, p, true));
        if p.buttons.is_empty() {
            return;
        }
    }
    commands
        .spawn((
            Panel::Bar,
            Shrink,
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(14.0),
                overflow: Overflow::clip(),
                ..panel(room)
            },
            BackgroundColor(theme::PANEL),
            BorderColor::all(edge),
            GlobalZIndex(z::PROMPT_BAR),
        ))
        .with_children(|c| {
            if !words_aside {
                spawn_words(c, p, false);
            }
            let size = match p.tone {
                Tone::Answer => theme::NOTE,
                _ => theme::BODY_S,
            };
            for (label, target) in &p.buttons {
                button(c, label, *target, size);
            }
        });
}

/// The question and its detail. `aside`: in the large panel on the left, else in the thin bar.
fn spawn_words(c: &mut ChildSpawnerCommands, p: &Prompt, aside: bool) {
    let color = if p.error { theme::error() } else { theme::TEXT };
    let (main, detail) = if aside {
        (theme::BODY_L, theme::BODY)
    } else {
        // A long enemy step takes more lines, in smaller type.
        let main = if p.text.chars().count() > 110 {
            theme::SMALL
        } else {
            theme::BODY_S
        };
        (if p.detail.is_empty() { main } else { 15.0 }, theme::SMALL)
    };
    let column = Node {
        flex_direction: FlexDirection::Column,
        flex_shrink: 1.0,
        row_gap: px(if aside { 10.0 } else { 0.0 }),
        ..default()
    };
    c.spawn((column, Pickable::IGNORE)).with_children(|c| {
        c.spawn(text(p.text.clone(), main, color));
        if !p.detail.is_empty() {
            c.spawn(text(p.detail.clone(), detail, theme::MUTED));
        }
    });
}

/// "Activate" on the cards that can answer the enemy's move.
fn tags(
    fight: Res<Playing>,
    mut commands: Commands,
    panels: Query<(Entity, &Panel)>,
    cards: Query<(&Home, &Look)>,
    mut shown: Local<Vec<Rect>>,
) {
    let now: Vec<Rect> = cards
        .iter()
        .filter(|(_, l)| l.answer)
        .map(|(h, _)| layout::answer_tag(layout::turned(h.rect, h.angle)))
        .collect();
    if *shown == now {
        return;
    }
    clear(&mut commands, &panels, Panel::Tags);
    for &r in &now {
        let say = fight.session.say(Ask::ActivateTag);
        commands
            .spawn((
                Panel::Tags,
                Node {
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border_radius: BorderRadius::all(px(7.0)),
                    ..place(r)
                },
                BackgroundColor(theme::GLOW),
                GlobalZIndex(z::PROMPT_TAGS),
                Pickable::IGNORE,
            ))
            .with_child(text(say, theme::NOTE, theme::BACKGROUND));
    }
    *shown = now;
}

/// The buttons over the held card as last put, and where.
#[derive(Default, PartialEq)]
struct ShownVerbs {
    buttons: Vec<(String, Target)>,
    at: Option<Vec2>,
}

/// Where the held card is: the one clicked, and the cards on screen.
#[derive(SystemParam)]
struct HeldCard<'w, 's> {
    clicked: Res<'w, Clicked>,
    cards: Query<'w, 's, (&'static Slot, &'static Home)>,
}

/// Buttons over the held card.
fn verbs(
    fight: Res<Playing>,
    held: HeldCard,
    mut commands: Commands,
    panels: Query<(Entity, &Panel)>,
    mut shown: Local<ShownVerbs>,
) {
    let HeldCard { clicked, cards } = held;
    let buttons = fight.held_buttons();
    // The card clicked, when it is the held one; else the first card holding that target.
    let clicked_home = clicked
        .0
        .filter(|s| fight.picking.held() == Some(s.target))
        .and_then(|s| cards.iter().find(|(c, _)| **c == s).map(|(_, h)| h.rect));
    let home = clicked_home.or_else(|| {
        cards
            .iter()
            .find(|(s, _)| fight.picking.held() == Some(s.target))
            .map(|(_, h)| h.rect)
    });
    let at = match (home, fight.picking.held()) {
        (Some(r), _) => Some(Vec2::new(r.center().x - 80.0, r.min.y)),
        (None, Some(Target::Power)) => {
            Some(fight.layout.table().player_bar.max - Vec2::new(160.0, 100.0))
        }
        _ => None,
    };
    let now = ShownVerbs { buttons, at };
    if *shown == now {
        return;
    }
    clear(&mut commands, &panels, Panel::Verbs);
    if let (false, Some(at)) = (now.buttons.is_empty(), now.at) {
        let layout = fight.layout;
        let (each, rise, least) = layout.pick((46.0, 66.0, 80.0), (66.0, 24.0, 44.0));
        // Larger text makes taller buttons.
        let height = each * theme::text_factor() * now.buttons.len() as f32;
        // Hand cards rise when held.
        let top = (at.y - height - rise).max(least);
        let min = Vec2::new(at.x.clamp(10.0, layout.screen().x - 170.0), top);
        commands
            .spawn((
                Panel::Verbs,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(min.x),
                    top: px(min.y),
                    width: px(160.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4.0),
                    ..default()
                },
                GlobalZIndex(z::PROMPT_VERBS),
                Pickable::IGNORE,
            ))
            .with_children(|c| {
                for (label, target) in &now.buttons {
                    button(c, label, *target, theme::BODY);
                }
            });
    }
    *shown = now;
}

fn picker(
    fight: Res<Playing>,
    mut commands: Commands,
    panels: Query<(Entity, &Panel)>,
    mut shown: Local<(usize, String, Layout)>,
) {
    let n = fight.picker().len();
    let question = fight.prompt().text;
    let layout = fight.layout;
    if shown.0 == n && (n == 0 || (shown.1 == question && shown.2 == layout)) {
        return;
    }
    *shown = (n, question.clone(), layout);
    clear(&mut commands, &panels, Panel::Picker);
    if n > 0 {
        commands
            .spawn((
                Panel::Picker,
                panel(layout.picker_panel(n)),
                BackgroundColor(theme::PANEL),
                BorderColor::all(theme::target()),
                GlobalZIndex(z::PROMPT_PICKER),
            ))
            .with_child(text(question, theme::BODY, theme::TEXT));
    }
}

fn choices(
    fight: Res<Playing>,
    mut commands: Commands,
    panels: Query<(Entity, &Panel)>,
    mut shown: Local<(Layout, Vec<Choice>)>,
) {
    let list = fight.choices();
    if shown.0 == fight.layout && shown.1 == list {
        return;
    }
    clear(&mut commands, &panels, Panel::Choices);
    if !list.is_empty() {
        let half = Vec2::new(330.0, 40.0 + 70.0 * list.len() as f32);
        let mid = fight.layout.screen() / 2.0;
        commands
            .spawn((
                Panel::Choices,
                Node {
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    row_gap: px(8.0),
                    ..panel(Rect::from_corners(mid - half, mid + half))
                },
                BackgroundColor(theme::PANEL),
                BorderColor::all(theme::GLOW),
                GlobalZIndex(z::PROMPT_PICKER),
            ))
            .with_children(|c| {
                c.spawn(text(
                    fight.session.say(Ask::PickNextPowerTitle),
                    theme::TITLE,
                    theme::TEXT,
                ));
                for choice in &list {
                    button(c, &choice.title, choice.target, theme::BODY);
                    c.spawn(text(choice.text.clone(), theme::LABEL, theme::MUTED));
                }
            });
    }
    *shown = (fight.layout, list);
}

fn outcome(f: &Fight) -> Option<Outcome> {
    (!f.end_dismissed && !f.playback.playing() && !f.session.mirror.watching())
        .then(|| f.session.bout.table()?.outcome())
        .flatten()
}

fn end(
    fight: Res<Playing>,
    mut commands: Commands,
    panels: Query<(Entity, &Panel)>,
    mut shown: Local<(Layout, Option<Outcome>)>,
) {
    let now = outcome(&fight);
    if *shown == (fight.layout, now) {
        return;
    }
    *shown = (fight.layout, now);
    clear(&mut commands, &panels, Panel::End);
    let Some(o) = now else { return };
    let (title, color) = match o {
        Outcome::Won => (fight.session.say(Ask::Victory), theme::selected()),
        Outcome::Lost => (fight.session.say(Ask::Defeat), theme::error()),
    };
    let (mid, half) = (fight.layout.screen() / 2.0, Vec2::new(360.0, 90.0));
    commands
        .spawn((
            Panel::End,
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(20.0),
                ..panel(Rect::from_corners(mid - half, mid + half))
            },
            BackgroundColor(theme::PANEL),
            BorderColor::all(color),
            GlobalZIndex(z::PROMPT_END),
        ))
        .with_children(|c| {
            c.spawn(text(title, theme::SCREEN, color));
            c.spawn((
                Node {
                    column_gap: px(12.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|c| {
                for (label, target) in fight.end_buttons() {
                    button(c, &label, target, theme::BODY);
                }
                button(
                    c,
                    &fight.session.say(Hud::LookAtBoard),
                    Target::LookAtBoard,
                    theme::BODY,
                );
            });
        });
}
