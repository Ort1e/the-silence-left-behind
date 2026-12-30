//! The traveler's page: who travels, the three stats with what they give, and the points to place.

use super::TreeView;
use super::gear::{PieceView, slot_icon, slot_name, stat_name};
use crate::scene::portrait;
use crate::text::{Gear, Route};
use crate::{Icon, Session};
use duel_core::content::Slot;
use duel_core::run::{Run, Stat};

/// A place of the traveler's page that holds a piece: a slot, worn or empty, or a piece of the bag.
pub struct PieceSlot {
    /// The slot's name, or the bag's.
    pub label: String,
    pub icon: Icon,
    pub piece: Option<PieceView>,
    pub picked: bool,
}

/// One stat's card.
pub struct StatCard {
    pub name: String,
    /// What the run has in it: points placed, gear and sets.
    pub points: i32,
    /// What one point gives.
    pub each: String,
    /// What the steps give, and whether each is reached.
    pub steps: Vec<(String, bool)>,
    /// A point can be put in it now.
    pub open: bool,
    pub picked: bool,
}

pub struct StatsView {
    pub title: String,
    pub doctrine: String,
    pub portrait: Icon,
    pub tint: [u8; 3],
    /// The points to place, or how to get one.
    pub points: String,
    pub note: String,
    /// In the order of `Stat::ALL`.
    pub stats: Vec<StatCard>,
    /// The three slots, then the bag: the places of `Session::pick_piece`. None before a piece is found.
    pub pieces: Vec<PieceSlot>,
    /// With a piece picked: what wearing it or taking it off changes.
    pub change: Option<String>,
    /// The words of the confirm button, once a stat or a piece is picked.
    pub place: Option<String>,
    pub wear: Option<String>,
    /// The words of the button to the Power tree.
    pub tree_button: String,
    /// The Power tree, shown in place of the stats and the gear.
    pub tree: Option<TreeView>,
}

impl StatsView {
    /// The page over a stop or a fight: the same, and nothing to pick.
    pub fn read(s: &Session) -> Option<StatsView> {
        let mut v = StatsView::of(s)?;
        v.note = s.say(Route::TravelerRead);
        for stat in &mut v.stats {
            (stat.open, stat.picked) = (false, false);
        }
        for card in v.tree.iter_mut().flat_map(|t| &mut t.cards) {
            (card.open, card.picked) = (false, false);
        }
        if let Some(tree) = &mut v.tree {
            tree.choose = None;
        }
        for place in &mut v.pieces {
            place.picked = false;
        }
        (v.change, v.place, v.wear) = (None, None, None);
        Some(v)
    }

    /// `None` without a run.
    pub fn of(s: &Session) -> Option<StatsView> {
        let run = s.flow.run()?;
        let a = s.content.archetype(&run.archetype)?;
        let (portrait, tint) = portrait(&run.archetype);
        let title = s.content.archetype_title(s.lang(), a);
        Some(StatsView {
            title: title.map_or_else(|| s.say(Route::Traveler), str::to_owned),
            doctrine: s.voice().archetype(a),
            portrait,
            tint,
            points: match run.stats.points {
                0 => s.say(Route::TravelerNoPoint {
                    fights: s.content.rules.stats.fights_per_point,
                }),
                n => s.say(Route::TravelerPoints { n }),
            },
            note: s.say(match s.pages.tree() {
                Some(_) => Route::TreeNote,
                None => Route::TravelerNote,
            }),
            stats: Stat::ALL.map(|stat| card(s, run, stat)).into(),
            place: s.stat_pick().map(|_| s.say(Route::TravelerPlace)),
            pieces: pieces(s, run),
            change: change(s, run),
            wear: wear_words(s, run),
            tree_button: s.say(Route::TreeButton),
            tree: TreeView::of(s, run),
        })
    }
}

fn card(s: &Session, run: &Run, stat: Stat) -> StatCard {
    let rules = &s.content.rules.stats;
    let (first, second) = run.steps(&s.content);
    let (name, each) = match stat {
        Stat::Vigor => (
            Route::StatVigor,
            Route::StatVigorEach {
                life: rules.vigor.life,
            },
        ),
        Stat::Focus => (Route::StatFocus, Route::StatFocusEach),
        Stat::Memory => (
            Route::StatMemory,
            Route::StatMemoryEach {
                percent: rules.memory.shards_percent,
            },
        ),
    };
    // The first step of Vigor gives nothing yet: it isn't told.
    let steps = match stat {
        Stat::Vigor => vec![(
            second,
            Route::StatVigorRest {
                at: second,
                percent: rules.vigor.rest_percent,
            },
        )],
        Stat::Focus => {
            let (one, two) = rules.focus_energy;
            let energy = |at, energy| (at, Route::StatFocusEnergy { at, energy });
            vec![energy(first, one), energy(second, two)]
        }
        Stat::Memory => vec![
            (
                first,
                Route::StatMemoryOffer {
                    at: first,
                    cards: rules.memory.offered,
                },
            ),
            (second, Route::StatMemoryRemoval { at: second }),
        ],
    };
    let points = run.stat(&s.content, stat);
    let step = |(at, line): (u32, Route)| {
        let line = s.say(line);
        match points >= at as i32 {
            true => (s.say(Route::StatReached { line }), true),
            false => (line, false),
        }
    };
    StatCard {
        name: s.say(name),
        points,
        each: s.say(each),
        steps: steps.into_iter().map(step).collect(),
        open: s.can_raise(stat),
        picked: s.stat_pick() == Some(stat),
    }
}

fn pieces(s: &Session, run: &Run) -> Vec<PieceSlot> {
    if run.gear.worn.is_empty() && run.gear.bag.is_empty() {
        return Vec::new();
    }
    let place = |label: String, icon: Icon, id: Option<&str>| PieceSlot {
        label,
        icon,
        piece: id.and_then(|id| PieceView::find(s, id)),
        picked: id.is_some() && s.piece_pick() == id,
    };
    let worn = Slot::ALL.map(|slot| {
        let id = run.gear.in_slot(&s.content, slot).map(|g| g.id.as_str());
        place(slot_name(s, slot), slot_icon(slot), id)
    });
    let bag = run.gear.bag.iter().filter_map(|id| {
        let icon = slot_icon(s.content.piece(id)?.slot);
        Some(place(s.say(Gear::Bag), icon, Some(id)))
    });
    worn.into_iter().chain(bag).collect()
}

/// The stats that the picked piece would move: `Vigor 1 → 3`.
fn change(s: &Session, run: &Run) -> Option<String> {
    let after = match s.with_piece_changed()? {
        Ok(after) => after,
        Err(_) => return Some(s.say(Gear::NoLifeLeft)),
    };
    let moved: Vec<String> = Stat::ALL
        .into_iter()
        .filter_map(|stat| {
            let (from, to) = (run.stat(&s.content, stat), after.stat(&s.content, stat));
            (from != to).then(|| {
                s.say(Gear::Change {
                    stat: stat_name(s, stat),
                    from,
                    to,
                })
            })
        })
        .collect();
    Some(match moved.is_empty() {
        true => s.say(Gear::NoChange),
        false => moved.join(", "),
    })
}

fn wear_words(s: &Session, run: &Run) -> Option<String> {
    let id = s.piece_pick()?;
    if !s.can_change_gear() {
        return None;
    }
    let name = PieceView::find(s, id)?.name;
    Some(s.say(match run.gear.worn.iter().any(|x| x == id) {
        true => Gear::TakeOff { name },
        false => Gear::Wear { name },
    }))
}
