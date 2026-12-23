//! Starting an effect: what each one sets going, by kind (cards moving, words, cards in flight).

use super::banner::banner;
use super::{Act, Acts, Passing, STRIKE, ghost, label, lean, pose};
use crate::layout::Effect;
use crate::layout::Layout;
use crate::look::card;
use crate::look::icons::Icons;
use crate::look::theme;
use crate::motion::tween::Pose;
use crate::stage::ENTRANCE_SECONDS;
use bevy::prelude::*;
use presenter::Icon;
use presenter::Voice;
use presenter::Who;
use presenter::text::Hud;

/// Starts an effect; `pace` stretches it.
pub fn start(
    commands: &mut Commands,
    acts: &mut Acts,
    (icons, voice, layout): (&Icons, Voice, Layout),
    e: Effect,
    pace: f32,
) {
    match e {
        Effect::Attack { .. }
        | Effect::Strike { .. }
        | Effect::Shake { .. }
        | Effect::Pulse { .. } => on_cards(acts, layout, e, pace),
        Effect::Negated { .. }
        | Effect::Life { .. }
        | Effect::Turn { .. }
        | Effect::Act { .. }
        | Effect::Entrance { .. }
        | Effect::SameSpot { .. } => words(commands, acts, (icons, voice, layout), e, pace),
        Effect::Fly { .. } | Effect::Announce { .. } => {
            flight(commands, (icons, voice, layout), e, pace);
        }
    }
}

/// What a card of the board does: lean, strike, shake, pulse.
fn on_cards(acts: &mut Acts, layout: Layout, e: Effect, pace: f32) {
    match e {
        Effect::Attack { id, way } => {
            acts.stop_lean(None);
            // It waits there while the move can be answered: the bar's message stays readable.
            let room = layout.lean_room();
            let lean = lean(way);
            let way = Vec2::new(lean.x, lean.y.clamp(-room, room));
            acts.start(id, Act::Lean(way), 0.2 * pace);
        }
        Effect::Strike { id, way } => {
            acts.stop_lean(Some(id));
            acts.start(id, Act::Strike(way), STRIKE * pace);
        }
        Effect::Shake { id } => acts.start(id, Act::Shake, STRIKE * pace),
        Effect::Pulse { id } => acts.start(id, Act::Flash(theme::FOCUS), 0.5 * pace),
        _ => {}
    }
}

/// The words that rise from the board, and the turn banners.
fn words(
    commands: &mut Commands,
    acts: &mut Acts,
    (icons, voice, layout): (&Icons, Voice, Layout),
    e: Effect,
    pace: f32,
) {
    let middle = layout.prompt_bar().center();
    match e {
        Effect::Negated { id, at } => {
            if let Some(id) = id {
                acts.stop_lean(Some(id));
                acts.start(id, Act::Flash(theme::error()), 0.6 * pace);
                acts.start(id, Act::Shake, 0.6 * pace);
            }
            label(
                commands,
                &voice.say(Hud::Negated),
                (theme::HEADING, theme::error()),
                at,
                0.9 * pace,
            );
        }
        Effect::Life { who, delta } => {
            let (s, color) = if delta < 0 {
                (format!("{delta}"), theme::error())
            } else {
                (format!("+{delta}"), theme::selected())
            };
            let away = match who {
                Who::Enemy => Vec2::new(0.0, 60.0),
                Who::Player => Vec2::new(0.0, -50.0),
            };
            label(
                commands,
                &s,
                (46.0, color),
                layout.life(who) + away,
                1.1 * pace,
            );
        }
        Effect::Turn { who, turn } => {
            let s = match who {
                Who::Player => Hud::YourTurnBanner { turn },
                Who::Enemy => Hud::EnemyTurnBanner { turn },
            };
            banner(
                commands,
                (icons, voice),
                (who, s, None),
                (middle, 0.9 * pace),
            );
        }
        Effect::Entrance { name, acts } => {
            let s = match acts {
                1 => Hud::BossName { name },
                _ => Hud::BossEntrance { name, acts },
            };
            banner(
                commands,
                (icons, voice),
                (Who::Enemy, s, Some(Icon::CrownedSkull)),
                (middle, ENTRANCE_SECONDS * pace),
            );
        }
        Effect::Act { who, act } => {
            banner(
                commands,
                (icons, voice),
                (who, Hud::ActBanner { act }, None),
                (middle, 1.3 * pace),
            );
        }
        Effect::SameSpot { who } => {
            banner(
                commands,
                (icons, voice),
                (who, Hud::SameSpot, None),
                (middle, 1.6 * pace),
            );
        }
        _ => {}
    }
}

/// A card that flies between two places, or is announced where it is.
fn flight(
    commands: &mut Commands,
    (icons, voice, layout): (&Icons, Voice, Layout),
    e: Effect,
    pace: f32,
) {
    match e {
        Effect::Fly {
            view,
            from,
            to,
            fade,
        } => {
            let size = from.size();
            let start = Pose {
                angle: card::turn(&view, layout),
                ..pose(from, size)
            };
            let end = pose(to, size);
            ghost(
                commands,
                (icons, voice, layout),
                &view,
                Passing::new((start, end), size, 0.35 * pace, fade),
            );
        }
        Effect::Announce { view, at } => {
            let p = pose(at, at.size());
            ghost(
                commands,
                (icons, voice, layout),
                &view,
                Passing::new((p, p), at.size(), 0.8 * pace, true),
            );
        }
        _ => {}
    }
}
