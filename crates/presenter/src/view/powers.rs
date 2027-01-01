//! The powers and relics book: every power of the classes (locked or not) and every relic that can be
//! found, a page each, extracted from the collection.

use super::collection::{Entry, Page, PageCategory, fresh, powers, relic_defs, relics};
use crate::session::{BookLocation, Session};
use crate::text::Collection;
use std::collections::BTreeSet;

/// The powers and relics book: a cover, a contents spread, then a page per list.
#[derive(Debug, Clone)]
pub struct PowersView {
    pub pages: Vec<Page>,
    /// The page shown, from 0; `None` on the cover and contents spread.
    pub at: Option<usize>,
    pub location: BookLocation,
    pub title: String,
}

/// Every power of the classes, then every relic that can be found: a page each.
pub fn powers_book(s: &Session) -> PowersView {
    let power_list = powers(s);
    let relic_list = relics(s);
    let powers_page = Page {
        name: s.say(Collection::Powers),
        category: PageCategory::PowersAndRelics,
        rows: vec![],
        lists: vec![(String::new(), power_list.clone())],
        enemy: false,
        seen: power_list.iter().filter(|e| e.on).count(),
        all: power_list.len(),
        new: BTreeSet::new(),
    };
    let relics_page = Page {
        name: s.say(Collection::Relics),
        category: PageCategory::PowersAndRelics,
        rows: vec![],
        lists: vec![(String::new(), relic_list.clone())],
        enemy: false,
        seen: relic_list.iter().filter(|e| e.on).count(),
        all: relic_list.len(),
        new: fresh(s, relic_defs(s).map(|r| &r.id)),
    };
    PowersView {
        pages: vec![powers_page, relics_page],
        at: s.pages.powers_page(),
        location: s.pages.powers_location(),
        title: s.say(Collection::PowersAndRelics),
    }
}

/// How many pages: the powers, the relics.
pub fn powers_page_count(s: &Session) -> usize {
    powers_book(s).pages.len()
}

/// The entries of the open list page.
pub fn powers_entries(s: &Session) -> Vec<Entry> {
    let view = powers_book(s);
    let Some(page) = view.at.and_then(|at| view.pages.get(at)) else {
        return vec![];
    };
    page.lists
        .iter()
        .flat_map(|(_, es)| es.iter().cloned())
        .collect()
}

/// What a page has that was not looked at yet.
pub(crate) fn powers_new(s: &Session, page: usize) -> BTreeSet<String> {
    powers_book(s)
        .pages
        .into_iter()
        .nth(page)
        .map(|p| p.new)
        .unwrap_or_default()
}

/// Is something of the powers book still to look at?
pub(crate) fn powers_waits(s: &Session) -> bool {
    !s.keeper.save.progress.fresh.found.is_empty()
        && powers_book(s).pages.iter().any(|p| !p.new.is_empty())
}
