//! The flavor text of a card (docs/lore/narrative.md, "Flavor text"): hidden until it is revealed.

use super::Session;
use crate::text::CardWord;
use duel_core::CardId;

impl Session {
    /// Flavor to show under the card's text; `None` if the card has none.
    pub fn flavor(&self, card: CardId) -> Option<String> {
        let text = self.content.card_flavor(self.lang(), card)?;
        Some(self.say(match self.flavor_read(card) {
            true => CardWord::Flavor {
                text: text.to_owned(),
            },
            false => CardWord::Hidden,
        }))
    }

    /// Is the card's flavor shown: a starter card, or one a won run revealed?
    pub fn flavor_read(&self, card: CardId) -> bool {
        let id = &self.content.cards.get(card).id;
        self.starter_card(id) || self.keeper.save.progress.revealed.contains(id)
    }
}
