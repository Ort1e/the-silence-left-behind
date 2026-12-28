//! The frame every run screen is drawn in (`docs/design/ui/system.md` section 2): the RunBar on top, the
//! Panel, the ActionBar below with Back on the left and the main action on the right. The rects are in
//! `layout/`; this puts the parts on the screen.

use crate::layout::run_bar::{self, Action, Info};
use crate::layout::sizes;
use crate::layout::{action_bar, pager};
use crate::look::button::{Role, Roled, button, button_node};
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::shrink::Shrink;
use crate::look::theme::{self, text};
use crate::place;
use crate::state::Fight;
use crate::target::{Go, NavGo, OverGo, RunGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::ecs::system::EntityCommands;
use bevy::prelude::*;
use presenter::Icon;
use presenter::text::{Help, Hud, Route, Stop};
use presenter::view::RunBarView;

/// The RunBar (the phone's chip).
#[derive(Component)]
pub struct RunBar;

/// The root of the RunBar of a fight, which waits under the screens laid over it.
#[derive(Component)]
pub struct FightBar;

/// The strip of the ActionBar.
#[derive(Component)]
pub struct ActionBar;

/// The Panel and the bars' strips, under everything else.
pub fn base(c: &mut ChildSpawnerCommands, f: &Fight) {
    let l = f.layout;
    c.spawn((
        panel::bundle(crate::layout::panel::area(l)),
        Pickable::IGNORE,
    ));
    bar_strip(c, f);
}

/// The strip of the ActionBar alone, over a scene.
pub fn bar_strip(c: &mut ChildSpawnerCommands, f: &Fight) {
    let bar = action_bar::bar(f.layout);
    c.spawn((ActionBar, strip(bar, 0.0), Pickable::IGNORE));
}

/// The column of a stop of the run: centered in the Panel, between the bars.
pub fn column<'a>(c: &'a mut ChildSpawnerCommands, f: &Fight) -> EntityCommands<'a> {
    let l = f.layout;
    let node = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: px(l.pick(sizes::SPACE_L, sizes::SPACE_S)),
        overflow: Overflow::clip(),
        ..place(crate::layout::panel::inner(l))
    };
    c.spawn((node, Shrink, Pickable::IGNORE))
}

/// Continue: the main action of a stop that is done, Back opens the run menu.
pub fn leave(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    let main = Some((
        f.session.say(Stop::Continue),
        Target::Screen(Go::Run(RunGo::Leave)),
    ));
    action_bar(c, f, icons, Target::Screen(Go::Over(OverGo::RunMenu)), main);
}

fn strip(r: Rect, radius: f32) -> impl Bundle {
    (
        Node {
            border: px(theme::EDGE).all(),
            border_radius: BorderRadius::all(px(radius)),
            ..place(r)
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(theme::PANEL_EDGE),
    )
}

/// A button at a rect: the parts' look, a label and its icon, if any.
fn button_at(
    c: &mut ChildSpawnerCommands,
    (r, target): (Rect, Target),
    role: Role,
    (icons, icon): (&Icons, Option<Icon>),
    label: Option<(&str, f32)>,
) {
    let color = role.text();
    let mut e = c.spawn((button_node(target), Roled(role), Shrink));
    e.entry::<Node>().and_modify(move |mut n| {
        let at = place(r);
        (n.position_type, n.left, n.top) = (at.position_type, at.left, at.top);
        (n.width, n.height, n.min_height) = (at.width, at.height, px(0.0));
        n.column_gap = px(sizes::SPACE_S);
        n.padding = UiRect::horizontal(px(sizes::SPACE_S));
    });
    e.with_children(|c| {
        if let Some(icon) = icon {
            c.spawn(icons.node(
                icon,
                label.map_or(r.height() * 0.55, |(_, s)| s + 2.0),
                color,
            ));
        }
        if let Some((label, size)) = label {
            c.spawn(text(label.to_owned(), size, color));
        }
    });
}

/// Back at the left, always there; the main action at the right, when the screen has one.
pub fn action_bar(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    back: Target,
    main: Option<(String, Target)>,
) {
    let label = f.session.say(Route::BackEsc);
    action_bar_as(c, f, icons, (label, back), main);
}

/// The same, with other words on Back (Resume, over a fight).
pub fn action_bar_as(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    (label, back): (String, Target),
    main: Option<(String, Target)>,
) {
    let l = f.layout;
    let size = l.pick(theme::BAR, theme::LABEL);
    let label = f.keyless(label);
    let icon = (icons, Role::Back.icon());
    button_at(
        c,
        (action_bar::back(l), back),
        Role::Back,
        icon,
        Some((&label, size)),
    );
    if let Some((label, target)) = main {
        let icon = (icons, Role::Main.icon());
        let at = action_bar::main(l);
        button_at(c, (at, target), Role::Main, icon, Some((&label, size)));
    }
}

/// On a result screen, between Back and the main action: the finished fight's board again.
pub fn look_at_board(c: &mut ChildSpawnerCommands, f: &Fight) {
    if !f.board_at_hand() {
        return;
    }
    let label = f.session.say(Hud::LookAtBoard);
    let target = Target::Screen(Go::Over(OverGo::Board));
    let node = Node {
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..place(action_bar::middle(f.layout))
    };
    c.spawn((node, Pickable::IGNORE))
        .with_children(|c| button(c, &label, target, theme::BODY));
}

/// A screen with nothing to go back to (the start menu): its own buttons in the places of Back and the main action.
pub fn ends(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    (left, right): ((String, Target), (String, Target)),
) {
    let l = f.layout;
    let size = l.pick(theme::BAR, theme::LABEL);
    for (at, (words, target)) in [(action_bar::back(l), left), (action_bar::main(l), right)] {
        let label = Some((words.as_str(), size));
        button_at(c, (at, target), Role::Secondary, (icons, None), label);
    }
}

/// The title of a screen, top left of the Panel.
pub fn title(c: &mut ChildSpawnerCommands, f: &Fight, words: String) {
    heading(c, f, &words, "");
}

/// The title of a screen, and under it a line that says what to do (left out when empty).
pub fn heading(c: &mut ChildSpawnerCommands, f: &Fight, words: &str, line: &str) {
    let l = f.layout;
    let at = l.pick(
        Rect::new(40.0, 84.0, 1880.0, 200.0),
        Rect::new(10.0, 8.0, 1160.0, 70.0),
    );
    let size = l.pick(theme::SCREEN, theme::HEADING);
    let mut area = c.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(l.pick(sizes::SPACE_S, 2.0)),
            align_items: l.pick(AlignItems::FlexStart, AlignItems::Center),
            ..crate::place(at)
        },
        Shrink,
        Pickable::IGNORE,
    ));
    area.with_children(|c| {
        c.spawn(text(words, size, theme::selected()));
        if !line.is_empty() {
            c.spawn(text(line, theme::BODY, theme::TEXT));
        }
    });
}

/// The big centered name over a menu's buttons.
pub fn banner(c: &mut ChildSpawnerCommands, f: &Fight, words: &str) {
    let l = f.layout;
    let at = l.pick(
        Rect::new(160.0, 170.0, 1760.0, 300.0),
        Rect::new(10.0, 8.0, 1160.0, 70.0),
    );
    let size = l.pick(theme::LOGO, theme::SCREEN);
    c.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..crate::place(at)
        },
        Shrink,
        Pickable::IGNORE,
    ))
    .with_child(text(words, size, theme::TEXT));
}

/// A layer over a screen: the Panel and an ActionBar with Back only; the screen under keeps its own bars.
pub fn overlay(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, back: Go) {
    base(c, f);
    action_bar(c, f, icons, Target::Screen(back), None);
}

/// A button of the Pager, if there is a page to go to: its words and where it leads.
pub type Turn = Option<(String, Target)>;

/// The Pager in the middle of the ActionBar: a button each way where there is a page to go to, and the label.
pub fn pager(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    (older, newer): (Turn, Turn),
    label: &str,
) {
    let l = f.layout;
    let size = l.pick(theme::BAR, theme::LABEL);
    for (at, go) in [(pager::older(l), older), (pager::newer(l), newer)] {
        if let Some((words, target)) = go {
            let role = Role::Secondary;
            button_at(c, (at, target), role, (icons, None), Some((&words, size)));
        }
    }
    plain(c, pager::label(l), (icons, None), (label, size));
}

/// What the run is at (life, floor, relics, powers) and the buttons of the run.
pub fn run_bar(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    bar(c, f, icons, false);
}

/// The RunBar over a fight: the enemy's slot is left to the HUD (`fight::hud`), which fills it with live
/// parts. A fight outside a run (a challenge, a replay) has no figures of the run, only the buttons.
pub fn fight_bar(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    bar(c, f, icons, true);
}

fn bar(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, fight: bool) {
    let run = RunBarView::of(&f.session);
    let l = f.layout;
    let radius = l.pick(0.0, theme::RADIUS_PILL);
    c.spawn((RunBar, strip(run_bar::bar(l), radius), Pickable::IGNORE));
    let size = l.pick(theme::BODY_S, theme::NOTE);
    for &i in run_bar::infos(l, fight) {
        let (Some(run), false) = (&run, i == Info::Enemy) else {
            continue;
        };
        let r = run_bar::info(l, i);
        let words = info_text(run, f.layout.compact(), i).to_owned();
        let icon = (icons, i.icon());
        match (l.compact(), i) {
            (false, Info::Relics | Info::Powers) => {
                let target = Target::Screen(match i {
                    Info::Relics => Go::Over(OverGo::Relics),
                    _ => Go::Run(RunGo::Inventory),
                });
                button_at(c, (r, target), Role::Secondary, icon, Some((&words, size)));
            }
            _ => plain(c, r, icon, (&words, size)),
        }
    }
    for &a in Action::shown(l) {
        let Some(r) = run_bar::action(l, a) else {
            continue;
        };
        let (words, target) = action(f, a);
        let label = l.pick(Some((words.as_str(), size)), None);
        let icon = (icons, Some(a.icon()));
        button_at(c, (r, target), Role::Secondary, icon, label);
    }
}

/// A figure of the run: its icon, then the words.
fn plain(
    c: &mut ChildSpawnerCommands,
    r: Rect,
    (icons, icon): (&Icons, Option<Icon>),
    words: (&str, f32),
) {
    let node = Node {
        align_items: AlignItems::Center,
        column_gap: px(sizes::SPACE_S),
        padding: UiRect::horizontal(px(sizes::SPACE_S)),
        overflow: Overflow::clip(),
        ..place(r)
    };
    c.spawn((node, Shrink, Pickable::IGNORE))
        .with_children(|c| {
            if let Some(icon) = icon {
                c.spawn(icons.node(icon, words.1 + 2.0, theme::TEXT));
            }
            c.spawn((
                text(words.0.to_owned(), words.1, theme::TEXT),
                TextLayout::no_wrap(),
            ));
        });
}

fn info_text(run: &RunBarView, compact: bool, i: Info) -> &str {
    match i {
        Info::Life if compact => &run.life_short,
        Info::Life => &run.life,
        Info::Floor if compact => &run.floor_short,
        Info::Floor => &run.floor,
        Info::Shards if compact => &run.shards_short,
        Info::Shards => &run.shards,
        Info::Relics => &run.relics,
        Info::Powers => &run.powers,
        Info::Enemy => "",
    }
}

fn action(f: &Fight, a: Action) -> (String, Target) {
    let s = &f.session;
    let (words, go) = match a {
        Action::Deck => (s.say(Stop::OpenDeck), Go::Over(OverGo::Deck)),
        Action::Log => (s.say(Hud::Log), Go::Over(OverGo::Log)),
        Action::Help => (s.say(Help::Open), Go::Nav(NavGo::Guide)),
        Action::Menu => (s.say(Hud::RunMenu), Go::Over(OverGo::RunMenu)),
    };
    (words, Target::Screen(go))
}
