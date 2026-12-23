//! The four zone rows and the cards on them.

use crate::fight::sync::{Area, Home, Want};
use crate::input::Clickable;
use crate::look::card;
use crate::look::icons::Icons;
use crate::look::theme;
use crate::state::Fight;
use crate::target::{Row, Target};
use crate::{Playing, Step, fight, place};
use bevy::prelude::*;
use presenter::Who;
use presenter::Zone;

/// The rows and the zones drawn under the cards.
#[derive(Component)]
struct Board;

pub fn plugin(app: &mut App) {
    // With the first table, not before: the zones are the enemy's.
    let first_or_relaid = has_table.and_then(fight::relaid);
    app.add_systems(Update, spawn.run_if(first_or_relaid).in_set(Step::Lay));
}

pub fn wanted(f: &Fight) -> Vec<Want> {
    let Some(g) = f.session.bout.table() else {
        return vec![];
    };
    let mut out = Vec::new();
    for who in [Who::Enemy, Who::Player] {
        let side = f.playback.stage().side(who);
        let monsters = side.monsters.iter().enumerate();
        let monsters = monsters.map(|(i, c)| (Zone::Monster(i), c));
        let spells = side.spell_traps.iter().enumerate();
        let spells = spells.map(|(i, c)| (Zone::SpellTrap(i), c));
        let field = std::iter::once((Zone::Field, &side.field_spell));
        for (zone, c) in monsters.chain(spells).chain(field) {
            let Some(c) = c else { continue };
            let rect = f.layout.zone(who, zone, g.zones(who, zone));
            let angle = card::turn(&c.view, f.layout);
            let rect = if angle == 0.0 {
                rect
            } else {
                f.layout.sideways(rect)
            };
            let home = Home { rect, angle, z: 2 };
            let mut w = Want::staged(f, Area::Field, Target::Field(who, zone), c, home);
            w.look.focused = !f.playback.playing() && g.focused(who, zone);
            out.push(w);
        }
        for (i, c) in side.played.iter().enumerate() {
            let home = Home {
                rect: f.layout.played(who, i),
                angle: 0.0,
                z: 20 + i as i32,
            };
            let mut w = Want::staged(f, Area::Played, Target::Played(who, i), c, home);
            w.stays = f.playback.stage().is_held(c.id);
            out.push(w);
        }
    }
    out
}

fn has_table(playing: Res<Playing>) -> bool {
    playing.session.bout.table().is_some()
}

/// The rows take the drops; the zones are only drawn.
/// Once, with the first fight, and again when the layout changes.
fn spawn(
    mut commands: Commands,
    playing: Res<Playing>,
    icons: Res<Icons>,
    old: Query<Entity, With<Board>>,
) {
    let layout = playing.layout;
    let Some(g) = playing.session.bout.table() else {
        return;
    };
    fight::clear(&mut commands, &old);
    for who in [Who::Enemy, Who::Player] {
        for row in [Row::Monsters, Row::SpellTraps, Row::Field] {
            commands.spawn((
                Board,
                place(layout.row(who, row)),
                Clickable(Target::Row(who, row)),
                GlobalZIndex(0),
            ));
            let count = match row {
                Row::Monsters => g.zones(who, Zone::Monster(0)),
                Row::SpellTraps => g.zones(who, Zone::SpellTrap(0)),
                Row::Field => 1,
            };
            for i in 0..count {
                let zone = match row {
                    Row::Monsters => Zone::Monster(i),
                    Row::SpellTraps => Zone::SpellTrap(i),
                    Row::Field => Zone::Field,
                };
                let n = g.zones(who, zone);
                commands
                    .spawn((
                        Board,
                        Node {
                            border: px(2.0).all(),
                            border_radius: BorderRadius::all(px(9.0)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..place(layout.zone(who, zone, n))
                        },
                        BackgroundColor(theme::ZONE),
                        BorderColor::all(theme::ZONE_EDGE),
                        GlobalZIndex(1),
                        Pickable::IGNORE,
                    ))
                    .with_child(icons.node(
                        presenter::Icon::for_zone(zone),
                        layout.pick(44.0, 32.0),
                        theme::ZONE_EDGE,
                    ));
            }
        }
    }
}
