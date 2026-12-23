//! A button: its look, whether it does something now.

use crate::Playing;
use crate::input::{Clickable, Hover};
use crate::look::hit_box;
use crate::look::theme::{self, text};
use crate::target::Target;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use bevy::ui::UiSystems;
use presenter::Icon;

/// On a phone, as tall as a finger needs: 44 CSS px at the scale of an 844x390 screen.
const TOUCH: f32 = 62.0;
/// And a menu's: its screens are only 540 high.
const TOUCH_BIG: f32 = 62.0;

pub fn plugin(app: &mut App) {
    app.add_systems(PostUpdate, touch_size.before(UiSystems::Layout));
}

/// A button without a height of its own gets a finger's on a phone, and a menu's gets less than on
/// the wide screen.
fn touch_size(fight: Res<Playing>, mut added: Query<&mut Node, Added<Button>>) {
    if !fight.layout.compact() {
        return;
    }
    for mut node in &mut added {
        node.min_height = match node.min_height {
            Val::Auto => px(TOUCH),
            Val::Px(h) if h > TOUCH_BIG => px(TOUCH_BIG),
            set => set,
        };
    }
}

/// What a button does, which sets its look (`docs/design/ui/system.md` section 2). One label per role:
/// Back, Confirm, Cancel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Role {
    /// The main action: gold fill, dark text, check mark.
    Main,
    #[default]
    Secondary,
    /// Back one step: a light edge, the return arrow, always at the ActionBar's left.
    Back,
    /// Abandon, resets: red fill, dark text, the hazard sign.
    Danger,
}

impl Role {
    pub const ALL: [Role; 4] = [Role::Main, Role::Secondary, Role::Back, Role::Danger];

    pub fn fill(self) -> Color {
        match self {
            Role::Main => theme::MAIN_FILL,
            Role::Danger => theme::danger_fill(),
            Role::Secondary | Role::Back => theme::BUTTON,
        }
    }

    pub fn text(self) -> Color {
        match self {
            Role::Main | Role::Danger => theme::DARK_TEXT,
            Role::Secondary | Role::Back => theme::TEXT,
        }
    }

    pub fn edge(self) -> Color {
        match self {
            Role::Back => theme::BACK_EDGE,
            Role::Main | Role::Secondary | Role::Danger => theme::PANEL_EDGE,
        }
    }

    /// The color of its focus ring.
    pub fn accent(self) -> Color {
        match self {
            Role::Main | Role::Secondary => theme::GLOW,
            Role::Back => theme::BACK_EDGE,
            Role::Danger => theme::danger_fill(),
        }
    }

    pub fn icon(self) -> Option<Icon> {
        match self {
            Role::Main => Some(Icon::CheckMark),
            Role::Back => Some(Icon::ReturnArrow),
            Role::Danger => Some(Icon::HazardSign),
            Role::Secondary => None,
        }
    }
}

/// A button, and whether it does something now.
#[derive(Component)]
pub struct Button {
    pub on: bool,
}

/// A button to click, in a flex parent.
pub fn button(c: &mut ChildSpawnerCommands, label: &str, target: Target, size: f32) {
    c.spawn(button_node(target))
        .with_child(text(label, size, theme::TEXT));
}

/// A button of a spec role (the ActionBar's Back and main action): it takes the role's fill and edge.
#[derive(Component)]
pub struct Roled(pub Role);

/// A button that leads on (start, back): its edge stands out.
#[derive(Component)]
pub struct Main;

/// A button to click that leads on, in a flex parent.
pub fn main(c: &mut ChildSpawnerCommands, label: &str, target: Target, size: f32) {
    c.spawn((
        Node {
            border: px(3.0).all(),
            ..frame()
        },
        look(target),
        Main,
    ))
    .with_child(text(label, size, theme::TEXT));
}

/// A button of a menu, easy to touch, in a column that stretches it.
pub fn big(c: &mut ChildSpawnerCommands, label: &str, target: Target) {
    c.spawn((
        Node {
            min_height: px(76.0),
            border: px(3.0).all(),
            ..frame()
        },
        look(target),
        Main,
    ))
    .with_child(text(label, theme::HEADING, theme::TEXT));
}

pub fn button_node(target: Target) -> impl Bundle {
    (frame(), look(target))
}

fn frame() -> Node {
    Node {
        border: px(2.0).all(),
        border_radius: BorderRadius::all(px(8.0)),
        padding: UiRect::axes(px(14.0), px(7.0)),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

fn look(target: Target) -> impl Bundle {
    (
        BackgroundColor(theme::BUTTON),
        BorderColor::all(theme::PANEL_EDGE),
        Button { on: true },
        Clickable(target),
    )
}

/// Which fixed buttons do something now.
pub fn enabled(fight: Res<Playing>, mut q: Query<(&Clickable, &mut Button)>) {
    for (c, mut b) in &mut q {
        let on = match c.0 {
            Target::EndTurn | Target::Next | Target::Skip | Target::Cancel | Target::Screen(_) => {
                fight.answers(c.0)
            }
            _ => true,
        };
        if b.on != on {
            b.on = on;
        }
    }
}

/// A button as it is, and the colors it is painted with.
#[derive(QueryData)]
#[query_data(mutable)]
pub struct ButtonLook {
    button: &'static Button,
    click: &'static Clickable,
    main: Has<Main>,
    danger: Has<crate::screens::Danger>,
    roled: Option<&'static Roled>,
    back: &'static mut BackgroundColor,
    border: &'static mut BorderColor,
}

pub fn paint(fight: Res<Playing>, hover: Res<Hover>, mut q: Query<ButtonLook>) {
    for mut look in &mut q {
        let (b, c, roled) = (look.button, look.click, look.roled);
        let (main, danger) = (look.main, look.danger);
        let hovered = b.on && hover.0 == Some(c.0);
        let chosen = matches!(c.0, Target::Screen(go) if fight.chosen(go));
        // The buttons that use a card.
        let gold = matches!(c.0, Target::Respond(_) | Target::Field(..));
        let lit = ((c.0 == Target::EndTurn && b.on) || gold).then_some(theme::GLOW);
        let rest = if main && b.on {
            theme::BUTTON_EDGE
        } else {
            roled.map_or(theme::PANEL_EDGE, |r| r.0.edge())
        };
        let edge = hit_box::border(rest, hovered, chosen, lit);
        look.back.set_if_neq(BackgroundColor(if b.on && danger {
            Role::Danger.fill()
        } else if let (true, Some(Roled(r))) = (b.on, roled) {
            r.fill()
        } else if b.on {
            theme::BUTTON
        } else {
            theme::BUTTON_OFF
        }));
        look.border.set_if_neq(BorderColor::all(edge));
    }
}
