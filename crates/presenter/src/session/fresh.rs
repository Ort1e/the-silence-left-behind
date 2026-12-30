//! What was found and not looked at yet, for the "new" marks on the gear and collection screens. A page turned to is
//! looked at: its marks leave the save, and stay on its cards and pieces while it is open.

use super::Session;
use crate::view::{binder_new, collection_new};
use std::collections::BTreeSet;

impl Session {
    /// A card or relic found and not looked at yet. The starters were never found.
    pub fn fresh(&self, id: &str) -> bool {
        let found = self.keeper.save.progress.fresh.found.contains(id);
        found && !self.starter_card(id) && !self.starter_relic(id)
    }

    /// A piece `class` found and that was not looked at yet.
    pub fn fresh_piece(&self, class: &str, id: &str) -> bool {
        let gear = &self.keeper.save.progress.fresh.gear;
        gear.get(class).is_some_and(|pieces| pieces.contains(id))
    }

    /// New on the open page: a card, a relic or a piece.
    pub fn marked(&self, id: &str) -> bool {
        self.pages.marked(id)
    }

    /// Turns the collection to a page, and looks at it.
    pub fn turn_collection(&mut self, page: usize) {
        self.pages.show_collection_page(page);
        let new = collection_new(self, page);
        let found = &mut self.keeper.save.progress.fresh.found;
        found.retain(|id| !new.contains(id));
        self.mark(new);
    }

    /// Turns the gear screen to a traveler, and looks at their pieces.
    pub fn turn_binder(&mut self, page: usize) {
        self.pages.show_binder_page(page);
        let Some((class, new)) = binder_new(self, page) else {
            return;
        };
        self.keeper.save.progress.fresh.gear.remove(&class);
        self.mark(new);
    }

    fn mark(&mut self, new: BTreeSet<String>) {
        let write = !new.is_empty();
        self.pages.mark(new);
        if write {
            self.keeper.write();
        }
    }
}
