//! The RunBar's icons; its parts and where they are: `layout/run_bar.rs`.

use crate::layout::run_bar::{Action, Info};
use presenter::Icon;

impl Info {
    pub fn icon(self) -> Option<Icon> {
        match self {
            Info::Life => Some(Icon::HeartPlus),
            Info::Floor => Some(Icon::Stairs),
            Info::Shards | Info::Relics => Some(Icon::Gems),
            Info::Powers => Some(Icon::StarSwirl),
            Info::Enemy => None,
        }
    }
}

impl Action {
    pub fn icon(self) -> Icon {
        match self {
            Action::Deck => Icon::CardPick,
            Action::Log => Icon::ScrollUnfurled,
            Action::Help => Icon::Help,
            Action::Menu => Icon::HamburgerMenu,
        }
    }
}
