//! The binder pages of the collection: a character's pieces numbered, a shadow until found, and their sets.

use super::collection::pool_cards;
use super::{Entry, Page};
use crate::session::Session;
use crate::text::{Collection, Gear};
use crate::view::screens::{PieceView, slot_icon, slot_name};
use duel_core::content::{ArchetypeDef, GearDef};
use duel_core::run::Pieces;

/// Where an unfound piece is to be had. An enemy not met yet isn't named.
fn source(s: &Session, g: &GearDef) -> String {
    let Some(enemy) = &g.signature_of else {
        return s.say(Collection::FromRoad);
    };
    let met = s.content.enemy(enemy);
    let met = met.filter(|e| {
        pool_cards(s, e)
            .iter()
            .any(|&c| s.seen(&s.content.cards.get(c).id))
    });
    match met {
        Some(e) => s.say(Collection::WornBy {
            name: s.voice().enemy(e),
        }),
        None => s.say(Collection::WornByStranger),
    }
}

/// The piece numbered `n`, found or not.
fn entry(s: &Session, n: usize, g: &GearDef, kept: Option<u8>) -> Entry {
    let slot = slot_name(s, g.slot);
    let line = s.say(Collection::Numbered { n, slot });
    let Some(temper) = kept else {
        return Entry {
            name: s.say(Collection::NotFound),
            line,
            text: source(s, g),
            on: false,
            piece: Some((slot_icon(g.slot), None)),
        };
    };
    let p = PieceView::tempered(s, g, temper);
    let parts = [Some(p.stats), p.tempered, p.effect, p.set];
    Entry {
        name: p.name,
        line,
        text: parts.into_iter().flatten().collect::<Vec<_>>().join("\n"),
        on: true,
        piece: Some((p.icon, Some(p.rarity))),
    }
}

/// The sets `class` can gather, each with how many of its pieces are recorded.
fn sets(s: &Session, class: &str, kept: &Pieces) -> Vec<Entry> {
    let c = &s.content;
    let of_set = |id: &str| {
        let pieces = c.gear.iter().filter(|g| c.finds(class, g));
        pieces
            .filter(|g| g.set.as_deref() == Some(id))
            .collect::<Vec<_>>()
    };
    let sets = c.gear_sets.iter().filter_map(|set| {
        let pieces = of_set(&set.id);
        let n = pieces.iter().filter(|g| kept.contains_key(&g.id)).count();
        let first = pieces.first()?;
        let name = c.cards.languages.gear_set_name(s.lang(), &set.id);
        Some(Entry {
            name: name.to_owned(),
            line: s.say(Collection::SetFound {
                n,
                all: pieces.len(),
            }),
            text: PieceView::of(s, first).set.unwrap_or_default(),
            on: n > 0,
            piece: None,
        })
    });
    sets.collect()
}

/// The binder page of `a`'s character.
pub(super) fn page(s: &Session, a: &ArchetypeDef) -> Page {
    let empty = Pieces::new();
    let binders = &s.keeper.save.progress.binders;
    let kept = binders.get(&a.id).map_or(&empty, |b| &b.pieces);
    let pieces = s.content.gear.iter().filter(|g| s.content.finds(&a.id, g));
    let entries: Vec<Entry> = pieces
        .enumerate()
        .map(|(i, g)| entry(s, i + 1, g, kept.get(&g.id).copied()))
        .collect();
    let title = s.content.archetype_title(s.lang(), a);
    Page {
        name: title.map_or_else(|| s.voice().archetype(a), str::to_owned),
        rows: vec![],
        seen: entries.iter().filter(|e| e.on).count(),
        all: entries.len(),
        lists: [
            (s.say(Gear::Heading), entries),
            (s.say(Gear::Sets), sets(s, &a.id, kept)),
        ]
        .into(),
        enemy: false,
    }
}
