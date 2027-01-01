//! What the screens beside the game show: the page each is on, where they go back to.

use super::{Inventory, Notes, TreePage};
use crate::changelog::Release;
use duel_core::run::Stat;
use std::collections::BTreeSet;

/// Where a book is: its closed cover, the contents spread, or one entry's spread.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum BookLocation {
    #[default]
    Cover,
    Contents,
    Page(usize),
}

impl BookLocation {
    /// The spread before this one; the cover has no previous spread.
    pub fn previous(self) -> BookLocation {
        match self {
            BookLocation::Cover => BookLocation::Cover,
            BookLocation::Contents => BookLocation::Cover,
            BookLocation::Page(0) => BookLocation::Contents,
            BookLocation::Page(i) => BookLocation::Page(i - 1),
        }
    }

    /// The spread after this one; the last entry stays on its spread.
    pub fn next(self, entries: usize) -> BookLocation {
        match self {
            BookLocation::Cover => BookLocation::Contents,
            BookLocation::Contents if entries > 0 => BookLocation::Page(0),
            BookLocation::Contents => BookLocation::Contents,
            BookLocation::Page(i) if i + 1 < entries => BookLocation::Page(i + 1),
            BookLocation::Page(_) => self,
        }
    }

    /// The numbers printed at the bottom of the left and right pages.
    pub fn numbers(self) -> (Option<usize>, Option<usize>) {
        match self {
            BookLocation::Cover => (None, None),
            BookLocation::Contents => (Some(1), Some(2)),
            BookLocation::Page(i) => (Some(2 * i + 3), Some(2 * i + 4)),
        }
    }
}

#[derive(Default)]
pub struct Pages {
    /// Challenge records screen: the page shown.
    records_page: usize,
    /// Collection screen: cover, contents, or the entry spread shown.
    collection: BookLocation,
    /// Gear screen: cover, contents, or the traveler spread shown.
    binder: BookLocation,
    /// Powers and relics book: cover, contents, or the entry spread shown.
    powers: BookLocation,
    /// Collection and gear screens: what was new on the page shown (`fresh.rs`).
    marked: BTreeSet<String>,
    /// Patch notes screen: what it lists.
    notes: Notes,
    /// Help book: cover, contents, or the section shown.
    guide: BookLocation,
    /// Powers screen: what it shows.
    inventory: Option<Inventory>,
    /// Traveler screen: the stat picked.
    stat_pick: Option<Stat>,
    /// Traveler screen: its page of the Power tree, if that one is shown.
    tree: Option<TreePage>,
    /// Traveler screen: the piece picked.
    piece_pick: Option<String>,
    /// "Show me" on screen.
    pub(super) demo: Option<Box<super::demo::Demo>>,
    /// A text the player asked to copy, until the window has put it on the clipboard.
    copy: Option<String>,
}

impl Pages {
    pub fn ask_copy(&mut self, text: String) {
        self.copy = Some(text);
    }

    pub fn wants_copy(&self) -> bool {
        self.copy.is_some()
    }

    /// The text to copy, once.
    pub fn take_copy(&mut self) -> Option<String> {
        self.copy.take()
    }

    pub fn records_page(&self) -> usize {
        self.records_page
    }

    pub fn show_records_page(&mut self, page: usize) {
        self.records_page = page;
    }

    pub fn collection_location(&self) -> BookLocation {
        self.collection
    }

    pub fn collection_page(&self) -> Option<usize> {
        match self.collection {
            BookLocation::Page(i) => Some(i),
            BookLocation::Cover | BookLocation::Contents => None,
        }
    }

    pub fn show_collection_page(&mut self, page: usize) {
        self.collection = BookLocation::Page(page);
    }

    /// Back to the contents spread.
    pub fn show_collection_contents(&mut self) {
        self.collection = BookLocation::Contents;
    }

    /// Close the collection on its cover.
    pub fn show_collection_cover(&mut self) {
        self.collection = BookLocation::Cover;
    }

    pub fn binder_location(&self) -> BookLocation {
        self.binder
    }

    pub fn binder_page(&self) -> Option<usize> {
        match self.binder {
            BookLocation::Page(i) => Some(i),
            BookLocation::Cover | BookLocation::Contents => None,
        }
    }

    pub fn show_binder_page(&mut self, page: usize) {
        self.binder = BookLocation::Page(page);
    }

    /// Back to the contents spread.
    pub fn show_binder_contents(&mut self) {
        self.binder = BookLocation::Contents;
    }

    /// Close the gear book on its cover.
    pub fn show_binder_cover(&mut self) {
        self.binder = BookLocation::Cover;
    }

    pub fn powers_location(&self) -> BookLocation {
        self.powers
    }

    pub fn powers_page(&self) -> Option<usize> {
        match self.powers {
            BookLocation::Page(i) => Some(i),
            BookLocation::Cover | BookLocation::Contents => None,
        }
    }

    pub fn show_powers_page(&mut self, page: usize) {
        self.powers = BookLocation::Page(page);
    }

    /// Back to the contents spread.
    pub fn show_powers_contents(&mut self) {
        self.powers = BookLocation::Contents;
    }

    /// Close the powers book on its cover.
    pub fn show_powers_cover(&mut self) {
        self.powers = BookLocation::Cover;
    }

    pub fn marked(&self, id: &str) -> bool {
        self.marked.contains(id)
    }

    pub(super) fn mark(&mut self, new: BTreeSet<String>) {
        self.marked = new;
    }

    pub fn notes(&self) -> &Notes {
        &self.notes
    }

    pub fn guide_location(&self) -> BookLocation {
        self.guide
    }

    /// Opens the help book there.
    pub fn show_guide(&mut self, at: BookLocation) {
        self.guide = at;
    }

    pub fn inventory(&self) -> Option<&Inventory> {
        self.inventory.as_ref()
    }

    pub(super) fn inventory_mut(&mut self) -> Option<&mut Inventory> {
        self.inventory.as_mut()
    }

    pub fn stat_pick(&self) -> Option<Stat> {
        self.stat_pick
    }

    pub(super) fn set_stat_pick(&mut self, stat: Option<Stat>) {
        self.stat_pick = stat;
    }

    pub fn tree(&self) -> Option<TreePage> {
        self.tree
    }

    pub(super) fn set_tree(&mut self, page: Option<TreePage>) {
        self.tree = page;
    }

    pub fn piece_pick(&self) -> Option<&str> {
        self.piece_pick.as_deref()
    }

    pub(super) fn set_piece_pick(&mut self, id: Option<String>) {
        self.piece_pick = id;
    }

    pub(super) fn set_inventory(&mut self, inventory: Option<Inventory>) {
        self.inventory = inventory;
    }

    pub(super) fn open_notes(
        &mut self,
        current: &str,
        news: bool,
        releases: Vec<&'static Release>,
    ) {
        self.notes = Notes {
            current: current.to_owned(),
            news,
            releases,
        };
    }

    /// The version whose news were just seen, once.
    pub(super) fn take_news(&mut self) -> Option<&str> {
        std::mem::take(&mut self.notes.news).then_some(self.notes.current.as_str())
    }
}

#[cfg(any(test, feature = "test-support"))]
impl Pages {
    pub fn set_news(&mut self, news: bool) {
        self.notes.news = news;
    }
}
