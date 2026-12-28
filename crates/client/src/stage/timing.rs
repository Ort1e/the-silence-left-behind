//! How long each event stays alone on screen.

use presenter::Speed;
use presenter::Spot;
use presenter::Who;
use presenter::view::EventView;

/// The boss title card's time on screen, in seconds at normal pace: the banner
/// and the wait it puts on the opening events share it.
pub const ENTRANCE_SECONDS: f32 = 4.0;

/// Seconds before the next event, at normal speed.
pub fn seconds(e: &EventView) -> f64 {
    match e {
        EventView::Moved { from, to, .. } => match (from.spot, to.spot) {
            // One after the other, overlapping.
            (Spot::Deck, Spot::Hand(_)) => 0.14,
            (Spot::Deck | Spot::Attached { .. }, _) | (_, Spot::Attached { .. }) => 0.16,
            (_, Spot::Monster(_)) => 0.40,
            _ => 0.28,
        },
        EventView::Attack { .. } => 0.40,
        // Until it hits: the way back is shown with what follows.
        EventView::Strike { .. } => 0.18,
        EventView::Activated { .. } | EventView::TurnedUp { .. } | EventView::TurnedDown { .. } => {
            0.50
        }
        EventView::PositionChanged { .. } => 0.35,
        EventView::Negated { .. } => 0.55,
        // Long enough to see which number goes.
        EventView::Chain {
            resolving: true, ..
        } => 0.45,
        EventView::LifeChanged { .. } => 0.45,
        EventView::TurnStarted { .. } => 0.80,
        EventView::ActBegan { .. } => 1.0,
        EventView::Ended(_) => 0.60,
        EventView::Equipped { .. } | EventView::Counters { .. } => 0.15,
        _ => 0.0,
    }
}

/// Longer or shorter. Slow is for the enemy turn: your own actions don't wait.
pub fn pace(speed: Speed, turn: Option<Who>) -> f64 {
    match speed {
        Speed::Fast => 0.5,
        Speed::Slow if turn == Some(Who::Enemy) => 1.6,
        _ => 1.0,
    }
}

/// Seconds between two enemy steps; `None`: until the player clicks "Next".
pub fn pause(speed: Speed) -> Option<f64> {
    match speed {
        Speed::Manual => None,
        Speed::Slow => Some(0.9),
        Speed::Normal => Some(0.45),
        Speed::Fast => Some(0.1),
    }
}
