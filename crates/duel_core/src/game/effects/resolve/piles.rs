//! Pile actions: cards moved between the deck, the graveyard, the banished cards and the hand.

use crate::card::{Action, CardId, Filter};
use crate::game::{Deed, LogEntry, Note};
use crate::game::{Game, Pile, Who, Zone};

impl Game {
    /// `SearchDeck`: the matching deck card (`choice` if picked) goes to `w`'s hand.
    pub(super) fn search_deck(&mut self, w: Who, f: &Filter, choice: Option<CardId>) {
        if let Some(i) = self.find(w, Pile::Deck, f, choice) {
            let c = self.move_card(w, Pile::Deck, i, Pile::Hand);
            self.note(LogEntry::Card {
                who: w,
                deed: Deed::AddToHand,
                card: c,
            });
        }
    }

    /// `AddBanishedToHand`: the matching banished card goes to `w`'s hand.
    pub(super) fn add_banished_to_hand(&mut self, w: Who, f: &Filter, choice: Option<CardId>) {
        if let Some(i) = self.find(w, Pile::Banished, f, choice) {
            let c = self.move_card(w, Pile::Banished, i, Pile::Hand);
            self.note(LogEntry::Card {
                who: w,
                deed: Deed::AddBanishedToHand,
                card: c,
            });
        }
    }

    /// `SetFromDeck`: the matching deck card is set face down, if a spell & trap zone is free.
    pub(super) fn set_from_deck(&mut self, w: Who, f: &Filter, choice: Option<CardId>) {
        if let Some(z) = self.side(w).free_spell_trap_zone()
            && let Some(i) = self.find(w, Pile::Deck, f, choice)
        {
            let (c, from) = self.take(w, Pile::Deck, i);
            self.set_spell_trap(w, z, c, from);
            self.focus = Some((w, Zone::SpellTrap(z)));
            self.note(LogEntry::Card {
                who: w,
                deed: Deed::SetFromDeck,
                card: c,
            });
        }
    }

    /// `SetFromDeckOrGraveyard`: the graveyard's copy of the chosen card if it has one, else the deck's.
    pub(super) fn set_from_deck_or_graveyard(
        &mut self,
        w: Who,
        f: &Filter,
        choice: Option<CardId>,
    ) {
        let graveyard = self.find(w, Pile::Graveyard, f, choice);
        let Some(i) = graveyard.filter(|&i| choice.is_none_or(|c| self.side(w).graveyard[i] == c))
        else {
            self.set_from_deck(w, f, choice);
            return;
        };
        if let Some(z) = self.side(w).free_spell_trap_zone() {
            let (c, from) = self.take(w, Pile::Graveyard, i);
            self.set_spell_trap(w, z, c, from);
            self.focus = Some((w, Zone::SpellTrap(z)));
            self.note(LogEntry::Card {
                who: w,
                deed: Deed::SetFromGraveyard,
                card: c,
            });
        }
    }

    /// `SendFromDeckToGraveyard`: the matching deck card goes to the graveyard.
    pub(super) fn send_from_deck_to_graveyard(
        &mut self,
        w: Who,
        f: &Filter,
        choice: Option<CardId>,
    ) {
        if let Some(i) = self.find(w, Pile::Deck, f, choice) {
            let c = self.move_card(w, Pile::Deck, i, Pile::Graveyard);
            self.note(LogEntry::Card {
                who: w,
                deed: Deed::SendFromDeck,
                card: c,
            });
        }
    }

    /// `ShuffleBanishedIntoDeck` resolved without a prompt: the first `max` matching banished cards.
    pub(super) fn shuffle_banished(&mut self, w: Who, a: &Action, max: u8) {
        let mut cards = self.recycle_options(w, a, &[]);
        cards.truncate(usize::from(max));
        self.shuffle_back(w, a, &cards);
    }

    /// `BanishFromOpponentGraveyard`: the opponent's last monster in the graveyard, else its last card.
    pub(super) fn banish_from_opponent_graveyard(&mut self, w: Who) {
        let o = w.other();
        let gy = &self.side(o).graveyard;
        let i = gy
            .iter()
            .rposition(|&c| self.card(c).kind.is_monster())
            .or(gy.len().checked_sub(1));
        if let Some(i) = i {
            let c = self.move_card(o, Pile::Graveyard, i, Pile::Banished);
            self.note(LogEntry::About {
                card: c,
                note: Note::LeftGraveyard,
            });
            self.was_banished(o, c);
        }
    }

    /// `ReturnBanished`: the effect's banished card comes back.
    pub(super) fn return_own_banished(&mut self, w: Who, card: Option<CardId>) {
        if let Some(c) = card {
            self.return_banished(w, c);
        }
    }
}
