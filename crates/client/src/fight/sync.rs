//! The card entities: compared with what the fight shows, spawned, removed or redrawn one by one,
//! never all at once (a card being dragged must live on).

use crate::fight::{badge, board, hand, piles, state_mark};
use crate::input::{Clickable, Draggable, Hover};
use crate::layout::Card;
use crate::look::icons::Icons;
use crate::look::{card, card_face, theme};
use crate::motion::effects::Acts;
use crate::motion::tween::{self, Motion};
use crate::state::Fight;
use crate::target::Target;
use crate::{Playing, Step, changed};
use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use presenter::Lang;
use presenter::view::CardView;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Area {
    Field,
    Played,
    Hand,
    Shelf,
    Drawer,
    Picker,
}

/// Which card on screen this entity is. `n`: its index, where one target can be there twice.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Slot {
    pub area: Area,
    pub n: usize,
    pub target: Target,
}

/// The card of the stage it shows: followed wherever it goes.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Staged(pub u32);

/// The card as drawn, and in which language.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Face(pub CardView, pub Lang);

/// Where it belongs (a dragged card goes back there).
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Home {
    pub rect: Rect,
    pub angle: f32,
    pub z: i32,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct Look {
    pub glow: bool,
    pub selected: bool,
    pub focused: bool,
    /// A tribute pick: its place among the picks, and how many there are.
    pub tribute: Option<(usize, usize)>,
    /// It can answer the open window.
    pub answer: bool,
    /// It can be chosen, and the game waits for it.
    pub target: bool,
    /// It glows because it can attack.
    pub attack: bool,
    /// Not an answer, while one is asked for.
    pub dim: bool,
}

/// A card that must be on screen.
#[derive(Debug, Clone, PartialEq)]
pub struct Want {
    /// Its id on the stage, and where it was when it appeared.
    pub staged: Option<(u32, Rect)>,
    pub slot: Slot,
    pub view: CardView,
    pub home: Home,
    pub look: Look,
    /// It stays where it is drawn, on its way to the board.
    pub stays: bool,
}

impl Want {
    pub fn new(f: &Fight, slot: Slot, view: CardView, home: Home) -> Want {
        let target = slot.target;
        let glow = f.glows(target);
        let responding = f.responding();
        Want {
            staged: None,
            stays: false,
            slot,
            view,
            home,
            look: Look {
                glow,
                selected: f.selected(target),
                tribute: f.tribute_order(target),
                focused: false,
                answer: glow && responding,
                target: glow && f.choosing(),
                attack: f.can_attack(target),
                dim: !glow && responding,
            },
        }
    }

    /// A card of the stage.
    pub fn staged(f: &Fight, area: Area, target: Target, c: &Card, home: Home) -> Want {
        Want {
            staged: Some((c.id, c.born)),
            ..Want::new(f, Slot { area, n: 0, target }, c.view.clone(), home)
        }
    }
}

pub fn wanted(f: &Fight) -> Vec<Want> {
    let mut out = board::wanted(f);
    out.extend(hand::wanted(f));
    out.extend(piles::wanted(f));
    out
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            sync.run_if(changed),
            tween::arrange,
            outline,
            badge::hover,
            state_mark::show,
        )
            .chain()
            .in_set(Step::Draw),
    );
}

/// A card entity and everything that may be redrawn on it.
#[derive(QueryData)]
#[query_data(mutable)]
struct CardState {
    entity: Entity,
    slot: &'static mut Slot,
    click: &'static mut Clickable,
    staged: Option<&'static Staged>,
    face: &'static mut Face,
    home: &'static mut Home,
    look: &'static mut Look,
    node: &'static mut Node,
}

fn sync(
    fight: Res<Playing>,
    icons: Res<Icons>,
    mut commands: Commands,
    mut cards: Query<CardState>,
) {
    let voice = fight.session.voice();
    let lang = voice.lang;
    let mut want = wanted(&fight);
    for mut card in &mut cards {
        let e = card.entity;
        let found = want.iter().position(|w| match (card.staged, w.staged) {
            (Some(a), Some((b, _))) => a.0 == b,
            (None, None) => w.slot == *card.slot,
            _ => false,
        });
        let Some(i) = found else {
            commands.entity(e).despawn();
            continue;
        };
        let mut w = want.swap_remove(i);
        if w.stays {
            w.home = *card.home;
        }
        let size = w.home.rect.size();
        let resized = card.home.rect.size().distance(size) > 0.1;
        if resized {
            (card.node.width, card.node.height) = (px(size.x), px(size.y));
        }
        if resized
            || card.slot.area != w.slot.area
            || card.face.0 != w.view
            || card.face.1 != lang
            || card.look.tribute != w.look.tribute
        {
            commands
                .entity(e)
                .despawn_related::<Children>()
                .with_children(|c| {
                    card_face::face(c, &icons, voice, &w.view, (size, fight.layout));
                    badge::chip(c, &icons, size, w.look.tribute);
                    state_mark::chip(c, &icons, size, w.slot.area);
                });
            card.face.set_if_neq(Face(w.view, lang));
        }
        card.slot.set_if_neq(w.slot);
        card.click.set_if_neq(Clickable(w.slot.target));
        card.home.set_if_neq(w.home);
        card.look.set_if_neq(w.look);
    }
    for w in want {
        let from = w.staged.map_or(w.home.rect, |(_, born)| born);
        let mut e = commands.spawn((
            w.slot,
            Face(w.view.clone(), lang),
            w.home,
            w.look,
            Motion::new(from, w.home.rect.size(), w.home.angle),
            Clickable(w.slot.target),
            card::frame(w.home.rect),
            GlobalZIndex(w.home.z),
            UiTransform::from_rotation(Rot2::radians(w.home.angle)),
        ));
        e.insert_if(Draggable, || w.slot.area != Area::Picker);
        if let Some((id, _)) = w.staged {
            e.insert(Staged(id));
        }
        let size = (w.home.rect.size(), fight.layout);
        e.with_children(|c| {
            card_face::face(c, &icons, voice, &w.view, size);
            badge::chip(c, &icons, size.0, w.look.tribute);
            state_mark::chip(c, &icons, size.0, w.slot.area);
        });
    }
}

/// What a card's frame says: why it glows, and the colors that show it.
#[derive(QueryData)]
#[query_data(mutable)]
struct CardFrame {
    slot: &'static Slot,
    face: &'static Face,
    look: &'static Look,
    staged: Option<&'static Staged>,
    border: &'static mut BorderColor,
    shadow: &'static mut BoxShadow,
    back: &'static mut BackgroundColor,
}

fn outline(time: Res<Time>, hover: Res<Hover>, acts: Res<Acts>, mut cards: Query<CardFrame>) {
    let pulse = crate::motion::pulse(time.elapsed_secs());
    for mut card in &mut cards {
        let (slot, face, look, staged) = (card.slot, card.face, card.look, card.staged);
        let hovered = hover.0 == Some(slot.target);
        let (color, glow) = if let Some(c) = staged.and_then(|s| acts.color(s.0)) {
            (c, true)
        } else if look.selected {
            (theme::selected(), true)
        } else if look.target {
            (theme::target(), true)
        } else if look.glow {
            (theme::GLOW, true)
        } else if look.focused {
            (theme::FOCUS, true)
        } else if hovered {
            (theme::TEXT, false)
        } else {
            let alpha = if look.dim { 0.18 } else { 0.45 };
            (theme::kind_color(face.0.kind).with_alpha(alpha), false)
        };
        card.border.set_if_neq(BorderColor::all(color));
        let waited = glow && !look.selected && (look.answer || look.target);
        card.shadow.set_if_neq(match waited {
            true => card::beat(color, pulse),
            false => card::shadow(glow.then_some(color)),
        });
        let dim = look.dim && !look.focused && !hovered;
        card.back.set_if_neq(BackgroundColor(if dim {
            theme::CARD_DIM
        } else {
            theme::CARD
        }));
    }
}
