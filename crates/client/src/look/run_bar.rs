//! The RunBar's icons; its parts and where they are: `layout/run_bar.rs`.

use crate::layout::run_bar::{Action, Info};
use presenter::{Destination, Icon};

impl Info {
    pub fn icon(self) -> Option<Icon> {
        match self {
            Info::Life => Some(Icon::HeartPlus),
            Info::Floor => Some(Icon::Stairs),
            Info::Shards => Some(Icon::TwoCoins),
            Info::Relics => Some(Destination::Relics.icon()),
            Info::Powers => Some(Destination::Powers.icon()),
            Info::Enemy => None,
        }
    }
}

impl Action {
    pub fn icon(self) -> Icon {
        let place = match self {
            Action::Traveler => Destination::Traveler,
            Action::Deck => Destination::Deck,
            Action::Log => Destination::Log,
            Action::Help => Destination::Help,
            Action::Menu => Destination::RunMenu,
        };
        place.icon()
    }
}
