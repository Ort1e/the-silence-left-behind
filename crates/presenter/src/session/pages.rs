//! What the screens beside the game show: the page each is on, where they go back to.

use super::{Guide, Inventory, Notes, Screen, TreePage};
use crate::changelog::Release;
use duel_core::run::Stat;
use std::collections::BTreeSet;

pub struct Pages {
    /// Challenge records screen: the page shown.
    records_page: usize,
    /// Collection screen: the page shown.
    collection_page: usize,
    /// Gear screen: the traveler shown.
    binder_page: usize,
    /// Collection and gear screens: what was new on the page shown (`fresh.rs`).
    marked: BTreeSet<String>,
    /// The screen the options were opened from, and go back to.
    options_from: Screen,
    /// Patch notes screen: what it lists.
    notes: Notes,
    /// Help screen: what it shows.
    guide: Guide,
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

impl Default for Pages {
    fn default() -> Pages {
        Pages {
            records_page: 0,
            collection_page: 0,
            binder_page: 0,
            marked: BTreeSet::new(),
            options_from: Screen::Menu,
            notes: Notes::default(),
            guide: Guide::default(),
            inventory: None,
            stat_pick: None,
            tree: None,
            piece_pick: None,
            demo: None,
            copy: None,
        }
    }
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

    pub fn collection_page(&self) -> usize {
        self.collection_page
    }

    pub fn show_collection_page(&mut self, page: usize) {
        self.collection_page = page;
    }

    pub fn binder_page(&self) -> usize {
        self.binder_page
    }

    pub fn show_binder_page(&mut self, page: usize) {
        self.binder_page = page;
    }

    pub fn marked(&self, id: &str) -> bool {
        self.marked.contains(id)
    }

    pub(super) fn mark(&mut self, new: BTreeSet<String>) {
        self.marked = new;
    }

    /// Where the options were opened from.
    pub fn options_from(&self) -> Screen {
        self.options_from
    }

    pub fn notes(&self) -> &Notes {
        &self.notes
    }

    pub fn guide(&self) -> &Guide {
        &self.guide
    }

    /// Shows another section of the help.
    pub fn show_guide_section(&mut self, section: usize) {
        self.guide.section = section;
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

    /// The options are opened over `from`.
    pub(super) fn open_options(&mut self, from: Screen) {
        self.options_from = from;
    }

    /// The help is opened over `from`, on the section it was on.
    pub(super) fn open_guide(&mut self, from: Screen) {
        self.guide.from = from;
    }

    /// Where the help was opened from.
    pub(super) fn guide_from(&self) -> Screen {
        self.guide.from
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
