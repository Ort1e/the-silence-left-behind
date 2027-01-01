//! The collection screen: every card of the classes, the generic cards and the enemies' cards, a page each,
//! grouped by rarity; a card not seen yet is a face-down slot. The powers and the relics are their own book
//! (`powers.rs`).

use super::{CardView, deck_key, relic_text};
use crate::session::{BookLocation, Session};
use crate::text::{CardWord, Collection};
use duel_core::CardId;
use duel_core::Rarity;
use duel_core::content::{ArchetypeDef, EnemyDef};
use duel_core::content::{GENERIC, RelicDef};
use duel_core::describe::{actions_text, capitalize};
use duel_core::run::unlock::{playable_doctrines, unlocked_powers};
use std::collections::BTreeSet;

/// One row of a page: the cards of a rarity (`None`: an enemy's, which have none).
#[derive(Debug, Clone)]
pub struct RarityRow {
    pub rarity: Option<Rarity>,
    /// The rarity's name.
    pub heading: Option<String>,
    /// Face down (`card: None`) if not seen yet.
    pub cards: Vec<CardView>,
}

/// A power or a relic, with what it does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    /// Power or relic, unlocked or locked.
    pub line: String,
    /// Empty for a relic not found yet.
    pub text: String,
    /// Unlocked, or found.
    pub on: bool,
    /// Says it was found since the page was last open.
    pub new: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageCategory {
    Doctrine,
    Cards,
    PowersAndRelics,
    Enemy,
}

#[derive(Debug, Clone)]
pub struct Page {
    pub name: String,
    pub category: PageCategory,
    pub rows: Vec<RarityRow>,
    /// The titled lists of the page without cards: powers and relics.
    pub lists: Vec<(String, Vec<Entry>)>,
    /// The page of an enemy.
    pub enemy: bool,
    pub seen: usize,
    pub all: usize,
    /// The ids of the cards or relics found and not looked at yet.
    pub new: BTreeSet<String>,
}

impl Page {
    /// The category and the page's name, for its heading and contents entry.
    pub fn title(&self, s: &Session) -> String {
        let category = match self.category {
            PageCategory::Doctrine => s.say(Collection::Doctrine),
            PageCategory::Cards => s.say(Collection::Cards),
            PageCategory::PowersAndRelics => s.say(Collection::Powers),
            PageCategory::Enemy => s.say(Collection::Enemies),
        };
        s.say(Collection::CategorizedPage {
            category,
            name: self.name.clone(),
        })
    }

    /// Its tab: the category, name and how many were seen.
    pub fn tab(&self, s: &Session) -> String {
        let (name, n, all) = (self.title(s), self.seen, self.all);
        s.say(Collection::Page { name, n, all })
    }
}

#[derive(Debug, Clone)]
pub struct CollectionView {
    pub pages: Vec<Page>,
    /// "N of M cards seen".
    pub cards_seen: String,
    /// "N of M flavor texts revealed".
    pub flavors: String,
    /// The page shown, from 0; `None` on the cover and contents spread.
    pub at: Option<usize>,
    pub location: BookLocation,
    pub title: String,
    pub hint: String,
    /// The label over the enemies' tabs.
    pub enemies: String,
}

/// The classes the save can play: the only ones the collection tells about.
pub fn playable(s: &Session) -> Vec<&ArchetypeDef> {
    let ids = playable_doctrines(&s.content, &s.keeper.save.progress.unlocked);
    let all = &s.content.archetypes;
    all.iter().filter(|a| ids.contains(&a.id)).collect()
}

/// The cards of a data folder that can be had: no draft.
fn cards_of(s: &Session, source: &str) -> Vec<CardId> {
    let mut cards = s.content.cards_from(source);
    cards.retain(|&c| !s.content.cards.get(c).draft);
    cards.sort_by_key(|&c| deck_key(&s.content.cards, c));
    cards
}

/// The cards an enemy plays: those found in its pools, without a draft, each once.
pub(super) fn pool_cards(s: &Session, e: &EnemyDef) -> Vec<CardId> {
    let mut cards: Vec<CardId> = e
        .pools
        .iter()
        .flat_map(|p| p.cards())
        .filter_map(|id| s.content.cards.find(id))
        .filter(|&c| !s.content.cards.get(c).draft)
        .collect();
    cards.sort_by_key(|&c| deck_key(&s.content.cards, c));
    cards.dedup();
    cards
}

fn slot(s: &Session, c: CardId) -> CardView {
    let d = s.content.cards.get(c);
    match s.seen(&d.id) {
        true => CardView::of_def(d, c),
        false => CardView::hidden(None),
    }
}

/// A page of cards: one row per rarity, or one row for an enemy.
fn page(s: &Session, category: PageCategory, name: String, cards: &[CardId]) -> Page {
    let enemy = category == PageCategory::Enemy;
    let rarities = match enemy {
        true => vec![None],
        false => [
            Rarity::Common,
            Rarity::Uncommon,
            Rarity::Rare,
            Rarity::Unique,
        ]
        .map(Some)
        .to_vec(),
    };
    let rows = rarities.into_iter().filter_map(|r| {
        let of = cards
            .iter()
            .filter(|&&c| enemy || Some(s.content.cards.get(c).rarity) == r);
        let row: Vec<CardView> = of.map(|&c| slot(s, c)).collect();
        (!row.is_empty()).then_some(RarityRow {
            rarity: r,
            heading: r.map(|r| s.say(CardWord::rarity(r))),
            cards: row,
        })
    });
    let seen = cards
        .iter()
        .filter(|&&c| s.seen(&s.content.cards.get(c).id));
    Page {
        name,
        category,
        rows: rows.collect(),
        lists: vec![],
        enemy,
        seen: seen.count(),
        all: cards.len(),
        new: fresh(s, cards.iter().map(|&c| &s.content.cards.get(c).id)),
    }
}

/// Those of these ids not looked at yet.
pub(super) fn fresh<'a>(s: &Session, ids: impl Iterator<Item = &'a String>) -> BTreeSet<String> {
    ids.filter(|id| s.fresh(id)).cloned().collect()
}

fn relic(s: &Session, r: &RelicDef) -> Entry {
    let on = s.seen(&r.id);
    Entry {
        name: match on {
            true => s.voice().relic(r),
            false => s.say(Collection::NotFound),
        },
        // Never found in a chest: a class's own from the first run.
        line: s.say(match s.starter_relic(&r.id) {
            true => Collection::StarterRelic,
            false => Collection::Relic,
        }),
        text: if on {
            relic_text(s.voice(), r)
        } else {
            String::new()
        },
        on,
        new: s.marked(&r.id).then(|| s.say(Collection::New)),
    }
}

/// Every power of the classes, unlocked or locked: a run's basic ones, those of a new save, those wins unlocked.
pub fn powers(s: &Session) -> Vec<Entry> {
    let unlocked = &s.keeper.save.progress.unlocked;
    let mut powers = Vec::new();
    for a in playable(s) {
        let mut owned = a.starting_powers();
        owned.extend(unlocked_powers(&s.content, &a.id, unlocked));
        for p in &a.powers {
            let on = owned.contains(&p.id);
            powers.push(Entry {
                name: s.voice().power(p),
                line: s.say(match on {
                    true => Collection::Unlocked,
                    false => Collection::Locked,
                }),
                text: capitalize(&actions_text(s.voice().language(), &p.actions)),
                on,
                new: None,
            });
        }
    }
    powers
}

pub(super) fn relic_defs(s: &Session) -> impl Iterator<Item = &RelicDef> {
    let class = playable(s).into_iter().flat_map(|a| &a.relics);
    class.chain(&s.content.relics).filter(|r| r.implemented())
}

/// Every relic that can be found: the classes' ones, then the generic ones.
pub fn relics(s: &Session) -> Vec<Entry> {
    relic_defs(s).map(|r| relic(s, r)).collect()
}

/// How many pages: the classes, the generic cards, the enemies.
pub fn page_count(s: &Session) -> usize {
    playable(s).len() + 1 + s.content.enemies.len()
}

/// What a page has that was not looked at yet.
pub(crate) fn collection_new(s: &Session, page: usize) -> BTreeSet<String> {
    let mut pages = collection(s).pages.into_iter();
    pages.nth(page).map(|p| p.new).unwrap_or_default()
}

/// Is something of the collection still to look at?
pub(crate) fn collection_waits(s: &Session) -> bool {
    !s.keeper.save.progress.fresh.found.is_empty()
        && collection(s).pages.iter().any(|p| !p.new.is_empty())
}

/// Every page, and the counters over all the cards.
pub fn collection(s: &Session) -> CollectionView {
    let c = &s.content;
    let mut pages = Vec::new();
    let mut all: Vec<CardId> = Vec::new();
    let mut add = |pages: &mut Vec<Page>, name: String, source: &str, category: PageCategory| {
        let cards = cards_of(s, source);
        pages.push(page(s, category, name, &cards));
        all.extend(cards);
    };
    for a in playable(s) {
        add(
            &mut pages,
            s.voice().archetype(a),
            &format!("archetypes/{}", a.id),
            PageCategory::Doctrine,
        );
    }
    add(
        &mut pages,
        s.say(Collection::Generic),
        GENERIC,
        PageCategory::Cards,
    );
    for e in &c.enemies {
        let cards = pool_cards(s, e);
        pages.push(page(s, PageCategory::Enemy, s.voice().enemy(e), &cards));
        // A Doctrine plays its class's cards, already counted with the class.
        if !c.rules.doctrines.contains(&e.id) {
            all.extend(cards);
        }
        // Its name tells what is ahead: hidden until one of its cards was seen.
        if let Some(p) = pages.last_mut().filter(|p| p.seen == 0) {
            p.name = s.say(Collection::Unmet);
        }
    }
    let seen = |&&card: &&CardId| s.seen(&c.cards.get(card).id);
    let n = all.iter().filter(seen).count();
    let cards_seen = s.say(Collection::CardsSeen { n, all: all.len() });
    let with_flavor: Vec<CardId> = all
        .into_iter()
        .filter(|&card| c.card_flavor(s.lang(), card).is_some())
        .collect();
    let read = with_flavor.iter().filter(|&&card| s.flavor_read(card));
    let n = read.count();
    let flavors = s.say(Collection::FlavorsRevealed {
        n,
        all: with_flavor.len(),
    });
    CollectionView {
        pages,
        cards_seen,
        flavors,
        at: s.pages.collection_page(),
        location: s.pages.collection_location(),
        title: s.say(Collection::Title),
        hint: s.say(Collection::Hint),
        enemies: s.say(Collection::Enemies),
    }
}
