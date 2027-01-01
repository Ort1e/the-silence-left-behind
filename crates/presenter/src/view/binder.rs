//! The gear screen: a page per traveler, their pieces by slot (a shadow until found) with how tempered each is, and
//! their sets.

use super::Entry;
use super::collection::{playable, pool_cards};
use crate::Icon;
use crate::scene::portrait;
use crate::session::{BookLocation, Session};
use crate::text::{Binder, Collection, Gear};
use crate::view::screens::{PieceView, slot_icon, slot_name};
use duel_core::Rarity;
use duel_core::content::{ArchetypeDef, GearDef, Slot};
use duel_core::run::{MAX_TEMPER, Pieces};
use std::collections::BTreeSet;

/// A traveler's button.
pub struct BinderTab {
    pub name: String,
    pub portrait: Icon,
    pub seen: usize,
    pub all: usize,
    /// Has pieces not looked at yet.
    pub new: bool,
}

/// One piece, found or not.
#[derive(Debug, Clone)]
pub struct BinderPiece {
    /// The piece's id, for choosing it as starting.
    pub id: String,
    /// Its index in `content.gear`, for the click target.
    pub gear_index: usize,
    pub name: String,
    pub icon: Icon,
    /// Known once it is found.
    pub rarity: Option<Rarity>,
    /// What it gives; where to find it until then.
    pub line: String,
    /// How tempered it is, of `MAX_TEMPER`; none until it is found.
    pub temper: Option<u8>,
    /// The same in words, once it is.
    pub tempered: Option<String>,
    /// Says it was found since the page was last open.
    pub new: Option<String>,
    /// Chosen as the starting piece of its slot.
    pub chosen: bool,
    /// The "Starting" mark, shown on chosen pieces.
    pub starting_label: Option<String>,
    /// Pointed at: its title, small line and text.
    pub about: [String; 3],
}

/// The traveler's starting loadout, for the book's odd page.
pub struct Loadout {
    pub heading: String,
    /// The chosen starting pieces, one per slot.
    pub worn: Vec<BinderPiece>,
    /// The bag, under the worn pieces; its label, shown when it is not empty.
    pub bag: (String, Vec<BinderPiece>),
}

pub struct BinderView {
    pub title: String,
    pub hint: String,
    /// How to choose the starting loadout; shown when a traveler is chosen.
    pub starting_hint: String,
    pub tabs: Vec<BinderTab>,
    /// The traveler shown, from 0; `None` on the cover and contents spread.
    pub at: Option<usize>,
    pub location: BookLocation,
    /// The traveler shown's name, for the page's heading.
    pub traveler_name: Option<String>,
    /// A column per slot: its name, its pieces.
    pub slots: Vec<(String, Vec<BinderPiece>)>,
    /// The heading of the sets, then each: `on` once a piece of it is found.
    pub sets: (String, Vec<Entry>),
    /// The traveler shown's current loadout.
    pub loadout: Loadout,
}

impl BinderView {
    /// The most a piece is tempered.
    pub const TEMPERS: u8 = MAX_TEMPER;

    pub fn of(s: &Session) -> BinderView {
        let travelers = playable(s);
        let location = s.pages.binder_location();
        let at = s
            .pages
            .binder_page()
            .map(|p| p.min(travelers.len().saturating_sub(1)));
        let (slots, sets) = at
            .and_then(|a| travelers.get(a))
            .map_or_else(Default::default, |a| page(s, a));
        let loadout = at
            .and_then(|a| travelers.get(a))
            .map_or_else(|| Loadout::empty(s), |a| loadout(s, a));
        let traveler_name = at
            .and_then(|a| travelers.get(a))
            .map(|a| s.voice().archetype(a));
        BinderView {
            title: s.say(Binder::Open),
            hint: s.say(Binder::Hint),
            starting_hint: s.say(Binder::StartingHint),
            tabs: travelers.iter().map(|a| tab(s, a)).collect(),
            at,
            location,
            traveler_name,
            slots,
            sets: (s.say(Gear::Sets), sets),
            loadout,
        }
    }

    /// What is told of the thing numbered `i`: the pieces, column after column, then the sets.
    pub fn about(&self, i: usize) -> Option<[String; 3]> {
        let pieces = self.slots.iter().flat_map(|(_, ps)| ps);
        let sets = self.sets.1.iter();
        pieces
            .map(|p| p.about.clone())
            .chain(sets.map(|e| [e.name.clone(), e.line.clone(), e.text.clone()]))
            .nth(i)
    }
}

/// How many travelers have a page.
pub fn binder_pages(s: &Session) -> usize {
    playable(s).len()
}

/// The traveler of a page, and their pieces not looked at yet.
pub(crate) fn binder_new(s: &Session, page: usize) -> Option<(String, BTreeSet<String>)> {
    let class = playable(s).get(page)?.id.clone();
    let gear = &s.keeper.save.progress.fresh.gear;
    let new = gear.get(&class).cloned().unwrap_or_default();
    Some((class, new))
}

/// Is a piece still to look at?
pub(crate) fn binder_waits(s: &Session) -> bool {
    (0..binder_pages(s)).any(|i| binder_new(s, i).is_some_and(|(_, new)| !new.is_empty()))
}

/// What `class` has recorded.
fn kept<'a>(s: &'a Session, class: &str) -> Option<&'a Pieces> {
    let binders = &s.keeper.save.progress.binders;
    binders.get(class).map(|b| &b.pieces)
}

fn tab(s: &Session, a: &ArchetypeDef) -> BinderTab {
    let kept = kept(s, &a.id);
    let pieces = s.content.gear.iter().filter(|g| s.content.finds(&a.id, g));
    let (all, seen) = pieces.fold((0, 0), |(all, seen), g| {
        let found = kept.is_some_and(|k| k.contains_key(&g.id));
        (all + 1, seen + usize::from(found))
    });
    let title = s.content.archetype_title(s.lang(), a);
    let name = title.map_or_else(|| s.voice().archetype(a), str::to_owned);
    BinderTab {
        name: s.say(Binder::Tab { name, n: seen, all }),
        portrait: portrait(&a.id).0,
        seen,
        all,
        new: s.content.gear.iter().any(|g| s.fresh_piece(&a.id, &g.id)),
    }
}

/// Where an unfound piece is to be had. An enemy not met yet isn't named.
fn source(s: &Session, g: &GearDef) -> String {
    let Some(enemy) = &g.signature_of else {
        return s.say(Binder::FromRoad);
    };
    let met = s.content.enemy(enemy);
    let met = met.filter(|e| {
        pool_cards(s, e)
            .iter()
            .any(|&c| s.seen(&s.content.cards.get(c).id))
    });
    match met {
        Some(e) => s.say(Binder::WornBy {
            name: s.voice().enemy(e),
        }),
        None => s.say(Binder::WornByStranger),
    }
}

/// The piece numbered `n`, tempered `temper` times if it is found; `chosen`: picked as starting.
fn piece(s: &Session, n: usize, g: &GearDef, temper: Option<u8>, chosen: bool) -> BinderPiece {
    let gear_index = s
        .content
        .gear
        .iter()
        .position(|x| x.id == g.id)
        .unwrap_or(0);
    let slot = slot_name(s, g.slot);
    let small = s.say(Binder::Numbered { n, slot });
    let Some(t) = temper else {
        let (name, from) = (s.say(Collection::NotFound), source(s, g));
        return BinderPiece {
            id: g.id.clone(),
            gear_index,
            name: name.clone(),
            icon: slot_icon(g.slot),
            rarity: None,
            line: from.clone(),
            temper,
            tempered: None,
            new: None,
            chosen: false,
            starting_label: None,
            about: [name, small, from],
        };
    };
    let p = PieceView::tempered(s, g, t);
    let parts = [Some(p.stats.clone()), p.tempered.clone(), p.effect, p.set];
    let text: Vec<String> = parts.into_iter().flatten().collect();
    BinderPiece {
        id: g.id.clone(),
        gear_index,
        name: p.name.clone(),
        icon: p.icon,
        rarity: Some(p.rarity),
        line: p.stats,
        temper,
        tempered: p.tempered,
        new: s.marked(&g.id).then(|| s.say(Collection::New)),
        chosen,
        starting_label: chosen.then(|| s.say(Binder::Starting)),
        about: [p.name, small, text.join("\n")],
    }
}

/// The sets `class` can gather, each with how many of its pieces are recorded.
fn sets(s: &Session, class: &str) -> Vec<Entry> {
    let (c, kept) = (&s.content, kept(s, class));
    let sets = c.gear_sets.iter().filter_map(|set| {
        let pieces = c.gear.iter().filter(|g| c.finds(class, g));
        let pieces: Vec<&GearDef> = pieces
            .filter(|g| g.set.as_deref() == Some(&set.id))
            .collect();
        let found = |g: &&&GearDef| kept.is_some_and(|k| k.contains_key(&g.id));
        let n = pieces.iter().filter(found).count();
        let first = pieces.first()?;
        let name = c.cards.languages.gear_set_name(s.lang(), &set.id);
        Some(Entry {
            name: name.to_owned(),
            line: s.say(Binder::SetFound {
                n,
                all: pieces.len(),
            }),
            text: PieceView::tempered(s, first, 0).set.unwrap_or_default(),
            on: n > 0,
            new: None,
        })
    });
    sets.collect()
}

type Columns = Vec<(String, Vec<BinderPiece>)>;

impl Loadout {
    fn empty(s: &Session) -> Loadout {
        Loadout {
            heading: s.say(Binder::Loadout),
            worn: Vec::new(),
            bag: (s.say(Gear::Bag), Vec::new()),
        }
    }
}

/// The starting loadout of `a`'s traveler: the pieces chosen in the binder, one per slot.
/// The run's live gear is the traveler screen's job, not this one.
fn loadout(s: &Session, a: &ArchetypeDef) -> Loadout {
    let mut out = Loadout::empty(s);
    let starting = s.starting_pieces(&a.id);
    let kept = kept(s, &a.id);
    let temper = |id: &str| kept.and_then(|k| k.get(id).copied());
    let mut n = 0;
    for id in &starting {
        let Some(g) = s.content.piece(id) else {
            continue;
        };
        n += 1;
        out.worn.push(piece(s, n, g, temper(id), true));
    }
    out
}

/// The page of `a`'s traveler.
fn page(s: &Session, a: &ArchetypeDef) -> (Columns, Vec<Entry>) {
    let kept = kept(s, &a.id);
    let starting = s.starting_pieces(&a.id);
    let pieces = s.content.gear.iter().filter(|g| s.content.finds(&a.id, g));
    let numbered: Vec<(usize, &GearDef)> = pieces.enumerate().collect();
    let column = |slot: Slot| {
        let of = numbered.iter().filter(|(_, g)| g.slot == slot);
        let of = of.map(|&(i, g)| {
            let temper = kept.and_then(|k| k.get(&g.id).copied());
            let chosen = starting.contains(&g.id);
            piece(s, i + 1, g, temper, chosen)
        });
        (slot_name(s, slot), of.collect())
    };
    (Slot::ALL.map(column).into(), sets(s, &a.id))
}
