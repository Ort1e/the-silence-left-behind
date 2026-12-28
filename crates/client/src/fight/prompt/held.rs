//! What stands by the cards: the "Activate" tags and the held card's verb buttons.

use super::{Panel, clear};
use crate::fight::sync::{Home, Look, Slot};
use crate::input::Clicked;
use crate::look::button::button;
use crate::look::theme::{self, text};
use crate::look::z;
use crate::target::Target;
use crate::{Playing, layout, place};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use presenter::text::Ask;

/// "Activate" on the cards that can answer the enemy's move.
pub(super) fn tags(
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
pub(super) struct ShownVerbs {
    buttons: Vec<(String, Target)>,
    at: Option<Vec2>,
}

/// Where the held card is: the one clicked, and the cards on screen.
#[derive(SystemParam)]
pub(super) struct HeldCard<'w, 's> {
    clicked: Res<'w, Clicked>,
    cards: Query<'w, 's, (&'static Slot, &'static Home)>,
}

/// Buttons over the held card.
pub(super) fn verbs(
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
