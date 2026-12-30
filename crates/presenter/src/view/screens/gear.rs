//! A piece of gear as every screen shows it, and the boss's choice of one.

use super::scene::SceneView;
use crate::text::{CardWord, Gear, Route, Stop};
use crate::{Icon, Session};
use duel_core::card::Rarity;
use duel_core::content::{GearDef, SetBonus, Slot};
use duel_core::run::{RunState, Stat};

/// One piece.
#[derive(Debug, Clone)]
pub struct PieceView {
    pub name: String,
    /// The name of its slot.
    pub slot: String,
    /// Its own picture, else its slot's.
    pub icon: Icon,
    pub rarity: Rarity,
    /// The rarity's word, for where the pips stand alone.
    pub rarity_name: String,
    /// What it gives: `+3 Focus, -1 Vigor`.
    pub stats: String,
    /// What it does in a fight, if anything.
    pub effect: Option<String>,
    /// Its set and what it gives, if it has one.
    pub set: Option<String>,
    /// How tempered it is, if it is.
    pub tempered: Option<String>,
    /// Not in the binder when this run began.
    pub new: Option<String>,
    /// On an offer: what is worn in its slot now.
    pub worn: Option<String>,
}

pub fn slot_icon(slot: Slot) -> Icon {
    match slot {
        Slot::Tool => Icon::OldLantern,
        Slot::Garb => Icon::Hanger,
        Slot::Token => Icon::RuneStone,
    }
}

pub fn slot_name(s: &Session, slot: Slot) -> String {
    s.say(match slot {
        Slot::Tool => Gear::Tool,
        Slot::Garb => Gear::Garb,
        Slot::Token => Gear::Token,
    })
}

pub fn stat_name(s: &Session, stat: Stat) -> String {
    s.say(match stat {
        Stat::Vigor => Route::StatVigor,
        Stat::Focus => Route::StatFocus,
        Stat::Memory => Route::StatMemory,
    })
}

fn set_line(s: &Session, id: &str) -> Option<String> {
    let set = s.content.gear_sets.iter().find(|x| x.id == id)?;
    let bonus = |b: &SetBonus| match b {
        &SetBonus::LowestStat(n) => s.say(Gear::SetLowest { n }),
        &SetBonus::Steps(first, second) => s.say(Gear::SetSteps { first, second }),
        SetBonus::Effect(e) => s.content.effect_text(s.lang(), e),
    };
    Some(
        s.say(Gear::Set {
            name: s
                .content
                .cards
                .languages
                .gear_set_name(s.lang(), id)
                .to_owned(),
            two: bonus(&set.two),
            three: bonus(&set.three),
        }),
    )
}

impl PieceView {
    /// The piece as its file says it, for one tempered `temper` times.
    pub(crate) fn tempered(s: &Session, g: &GearDef, temper: u8) -> PieceView {
        let mut points = [g.stats.vigor, g.stats.focus, g.stats.memory];
        points[g.main_stat() as usize] += i32::from(temper);
        let stats: Vec<String> = Stat::ALL
            .into_iter()
            .zip(points)
            .filter(|&(_, n)| n != 0)
            .map(|(stat, n)| {
                s.say(Gear::Points {
                    n: format!("{n:+}"),
                    stat: stat_name(s, stat),
                })
            })
            .collect();
        PieceView {
            effect: g
                .effect
                .as_ref()
                .map(|e| s.content.effect_text(s.lang(), e)),
            name: s
                .content
                .cards
                .languages
                .gear_name(s.lang(), &g.id)
                .to_owned(),
            slot: slot_name(s, g.slot),
            icon: g
                .icon
                .as_deref()
                .and_then(Icon::from_name)
                .unwrap_or_else(|| slot_icon(g.slot)),
            rarity: g.rarity,
            rarity_name: s.say(CardWord::rarity(g.rarity)),
            stats: stats.join(", "),
            set: g.set.as_deref().and_then(|id| set_line(s, id)),
            tempered: (temper > 0).then(|| {
                s.say(match temper {
                    1 => Gear::Tempered,
                    _ => Gear::Foil,
                })
            }),
            new: None,
            worn: None,
        }
    }

    /// The piece as the run on screen has it.
    pub fn of(s: &Session, g: &GearDef) -> PieceView {
        let gear = s.flow.run().map(|r| &r.gear);
        let kept = gear.and_then(|x| x.tempered.get(&g.id).copied());
        let mut view = PieceView::tempered(s, g, kept.unwrap_or(0));
        let new = gear.is_some_and(|x| x.found.contains_key(&g.id) && kept.is_none());
        view.new = new.then(|| s.say(Gear::NewInBinder));
        view
    }

    /// The piece on offer, beside what is worn in its slot. Nothing worn at all: nothing to compare.
    pub(crate) fn offered(s: &Session, id: &str) -> Option<PieceView> {
        let g = s.content.piece(id)?;
        let mut view = PieceView::of(s, g);
        let gear = s.flow.run().map(|r| &r.gear);
        let gear = gear.filter(|x| !x.worn.is_empty());
        view.worn = gear.map(|x| match x.in_slot(&s.content, g.slot) {
            Some(now) => {
                let now = PieceView::of(s, now);
                let (name, stats) = (now.name, now.stats);
                s.say(Gear::Worn { name, stats })
            }
            None => s.say(Gear::WornNone),
        });
        Some(view)
    }

    pub(crate) fn find(s: &Session, id: &str) -> Option<PieceView> {
        s.content.piece(id).map(|g| PieceView::of(s, g))
    }
}

pub struct GearOfferView {
    /// The boss just beaten; no one before the run's first choice.
    pub scene: SceneView,
    pub title: String,
    pub line: String,
    /// In the order of the offer: the slots of `Session::pick_upgrade`.
    pub offer: Vec<PieceView>,
    /// The main button's words; none while a replay is watched.
    pub take: Option<String>,
}

impl GearOfferView {
    pub fn of(s: &Session) -> Option<GearOfferView> {
        let run = s.flow.run()?;
        let ids = run.gear_offered()?;
        let first = run.state == RunState::Map;
        let offer: Vec<PieceView> = ids
            .iter()
            .filter_map(|id| PieceView::offered(s, id))
            .collect();
        let take = (!s.mirror.watching()).then(|| {
            let picked = s.flow.picked().first().and_then(|&i| offer.get(i));
            s.say(match picked {
                Some(p) => Gear::Take {
                    name: p.name.clone(),
                },
                None => Gear::TakeNone,
            })
        });
        let boss = run.at().and_then(|at| run.map.node(at));
        let (title, line) = match first {
            true => (Stop::SettingOut, Gear::StartHint),
            false => (Stop::BossBeaten, Gear::FoundHint),
        };
        let boss = boss.map_or("", |n| &n.enemy);
        Some(GearOfferView {
            scene: SceneView::of(s, boss),
            title: s.say(title),
            line: s.say(line),
            offer,
            take,
        })
    }
}
