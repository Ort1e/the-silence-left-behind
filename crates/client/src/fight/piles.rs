//! Piles on the side, the shelf beside the hand, the drawer of an open pile, the card picker.

use crate::fight::sync::{Area, Home, Slot, Want};
use crate::input::Clickable;
use crate::layout::Layout;
use crate::look::hit_box;
use crate::look::icons::Icons;
use crate::look::shrink::Shrink;
use crate::look::theme::{self, text};
use crate::look::z;
use crate::state::Fight;
use crate::target::{Pile, Target};
use crate::{Playing, Step, changed, fight, place};
use bevy::prelude::*;
use presenter::Icon;
use presenter::text::Hud;

/// The label of a pile.
#[derive(Component)]
pub(crate) struct Count(pub Pile);

#[derive(Component)]
struct PileBox;

#[derive(Component)]
pub(crate) struct DrawerPanel;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, spawn.run_if(fight::relaid).in_set(Step::Lay))
        .add_systems(
            Update,
            (counts, drawer, edges).run_if(changed).in_set(Step::Draw),
        );
}

pub fn wanted(f: &Fight) -> Vec<Want> {
    let mut out = Vec::new();
    let shelf = f.shelf();
    let n = shelf.len();
    for (i, s) in shelf.into_iter().enumerate() {
        let home = Home {
            rect: f.layout.shelf(i, n),
            angle: 0.0,
            z: 30 + i as i32,
        };
        let slot = Slot {
            area: Area::Shelf,
            n: 0,
            target: Target::Card(s.item),
        };
        let mut w = Want::new(f, slot, s.view, home);
        w.look.selected |= s.selected;
        out.push(w);
    }
    let picker = f.picker();
    let n = picker.len();
    for (i, s) in picker.into_iter().enumerate() {
        let home = Home {
            rect: f.layout.picker(i, n),
            angle: 0.0,
            z: 71,
        };
        let slot = Slot {
            area: Area::Picker,
            n: 0,
            target: Target::Card(s.item),
        };
        let mut w = Want::new(f, slot, s.view, home);
        w.look.selected |= s.selected;
        out.push(w);
    }
    if let (Some(p), Some(g)) = (f.nav.drawer(), f.session.bout.table()) {
        let cards = f.drawer_cards(p);
        let n = cards.len();
        for (i, (c, copies)) in cards.into_iter().enumerate() {
            let home = Home {
                rect: f.layout.drawer(i, n),
                angle: 0.0,
                z: 61 + (i / f.layout.drawer_per_row()) as i32,
            };
            let target = Fight::drawer_target(p, c);
            let mut view = g.card_view(c);
            view.copies = copies;
            let slot = Slot {
                area: Area::Drawer,
                n: i,
                target,
            };
            out.push(Want::new(f, slot, view, home));
        }
    }
    out
}

fn side_color(p: Pile) -> Color {
    match p {
        Pile::EnemyGraveyard | Pile::EnemyBanished => theme::ENEMY,
        _ => theme::player(),
    }
}

fn pile_icon(p: Pile) -> Icon {
    match p {
        Pile::Graveyard | Pile::EnemyGraveyard => Icon::Tombstone,
        Pile::Banished | Pile::EnemyBanished => Icon::Vortex,
        Pile::Extra => Icon::Portal,
        Pile::Deck => Icon::Stack,
    }
}

/// A pile's box: a wide chip (icon, then name and count) on wide, a column on a phone.
fn box_at(r: Rect, color: Color, layout: Layout) -> impl Bundle {
    (
        Node {
            border: px(2.0).all(),
            border_radius: BorderRadius::all(px(9.0)),
            flex_direction: layout.pick(FlexDirection::Row, FlexDirection::Column),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: px(8.0),
            row_gap: px(8.0),
            ..place(r)
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(color.with_alpha(0.5)),
        GlobalZIndex(1),
    )
}

fn spawn(
    mut commands: Commands,
    playing: Res<Playing>,
    icons: Res<Icons>,
    old: Query<Entity, With<PileBox>>,
) {
    fight::clear(&mut commands, &old);
    let layout = playing.layout;
    for p in Pile::ALL {
        let color = side_color(p);
        let mut node = commands.spawn((
            PileBox,
            Shrink,
            box_at(layout.pile(p), color, layout),
            Clickable(Target::Pile(p)),
        ));
        let (icon, size) = layout.pick((30.0, theme::LABEL), (28.0, theme::TINY));
        node.with_child(icons.node(pile_icon(p), icon, color));
        node.with_children(|c| {
            let mut count = c.spawn((Count(p), text("", size, theme::TEXT)));
            // A phone's narrow pile: the count wraps.
            if layout.compact() {
                count.insert(TextLayout::justify(Justify::Center));
            }
        });
    }
}

/// A pile with a card to answer with or to choose.
fn edges(fight: Res<Playing>, mut boxes: Query<(&Clickable, &mut BorderColor), With<PileBox>>) {
    let on = if fight.choosing() {
        theme::target()
    } else {
        theme::GLOW
    };
    for (c, mut border) in &mut boxes {
        let Target::Pile(p) = c.0 else { continue };
        let lit = fight.pile_glows(p).then_some(on);
        let color = hit_box::border(side_color(p).with_alpha(0.5), false, false, lit);
        border.set_if_neq(BorderColor::all(color));
    }
}

fn counts(fight: Res<Playing>, mut labels: Query<(&Count, &mut Text)>) {
    for (Count(p), mut t) in &mut labels {
        let name = fight.session.say(Hud::pile_count(p.name()));
        let n = fight.playback.stage().pile(*p);
        t.set_if_neq(Text::new(fight.session.say(Hud::PileCount { name, n })));
    }
}

fn drawer(
    fight: Res<Playing>,
    mut commands: Commands,
    open: Query<Entity, With<DrawerPanel>>,
    mut shown: Local<Option<(Layout, Option<Pile>)>>,
) {
    let now = (fight.layout, fight.nav.drawer());
    if *shown == Some(now) {
        return;
    }
    *shown = Some(now);
    for e in &open {
        commands.entity(e).despawn();
    }
    let Some(p) = fight.nav.drawer() else { return };
    commands
        .spawn((
            DrawerPanel,
            Node {
                border: px(2.0).all(),
                border_radius: BorderRadius::all(px(12.0)),
                padding: px(10.0).all(),
                ..place(fight.layout.table().drawer)
            },
            BackgroundColor(theme::PANEL),
            BorderColor::all(theme::PANEL_EDGE),
            GlobalZIndex(z::DRAWER),
        ))
        .with_child(text(closes(&fight, p), theme::LABEL, theme::MUTED));
}

/// The drawer's title; how to close it, for who has a keyboard.
fn closes(f: &Fight, p: Pile) -> String {
    let title = f.session.say(Hud::pile_title(p.name()));
    f.keyless(f.session.say(Hud::PileCloses { title }))
}
