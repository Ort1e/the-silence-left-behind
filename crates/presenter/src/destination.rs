//! Where the player goes from a menu: each destination with the one icon it has everywhere.

use crate::Icon;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destination {
    /// On with the run: the saved one, or the one under the run menu.
    Resume,
    NewRun,
    Daily,
    Records,
    /// The gear found, for good.
    Gear,
    Collection,
    Help,
    Tutorial,
    Options,
    Credits,
    Quit,
    Report,
    /// The start menu.
    Home,
    Abandon,
    Reset,
    Traveler,
    Branches,
    Powers,
    Relics,
    Deck,
    Log,
    RunMenu,
}

impl Destination {
    pub const ALL: [Destination; 22] = [
        Destination::Resume,
        Destination::NewRun,
        Destination::Daily,
        Destination::Records,
        Destination::Gear,
        Destination::Collection,
        Destination::Help,
        Destination::Tutorial,
        Destination::Options,
        Destination::Credits,
        Destination::Quit,
        Destination::Report,
        Destination::Home,
        Destination::Abandon,
        Destination::Reset,
        Destination::Traveler,
        Destination::Branches,
        Destination::Powers,
        Destination::Relics,
        Destination::Deck,
        Destination::Log,
        Destination::RunMenu,
    ];

    pub fn icon(self) -> Icon {
        match self {
            Destination::Resume => Icon::WalkingBoot,
            Destination::NewRun => Icon::StoneBridge,
            Destination::Daily => Icon::Sunrise,
            Destination::Records => Icon::Crown,
            Destination::Gear => Icon::SwapBag,
            Destination::Collection => Icon::OpenBook,
            Destination::Help => Icon::Help,
            Destination::Tutorial => Icon::Sprout,
            Destination::Options => Icon::Cog,
            Destination::Credits => Icon::QuillInk,
            Destination::Quit => Icon::ExitDoor,
            Destination::Report => Icon::TiedScroll,
            Destination::Home => Icon::EntryDoor,
            Destination::Abandon | Destination::Reset => Icon::HazardSign,
            Destination::Traveler => Icon::Person,
            Destination::Branches => Icon::FamilyTree,
            Destination::Powers => Icon::StarSwirl,
            Destination::Relics => Icon::Gems,
            Destination::Deck => Icon::CardPick,
            Destination::Log => Icon::ScrollUnfurled,
            Destination::RunMenu => Icon::HamburgerMenu,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two destinations never share an icon, but for the two that destroy something: the hazard sign.
    #[test]
    fn each_destination_has_its_own_icon() {
        for (n, a) in Destination::ALL.iter().enumerate() {
            for b in &Destination::ALL[n + 1..] {
                let hazard = a.icon() == Icon::HazardSign && b.icon() == Icon::HazardSign;
                assert!(hazard || a.icon() != b.icon(), "{a:?} and {b:?}");
            }
        }
    }
}
