//! The run's map.

use super::gear::PieceView;
use crate::Session;
use crate::text::{Challenge, Hud, Route};
use duel_core::run::{Map, NodeKind, NodeRef, Run};

pub struct MapView<'a> {
    pub title: String,
    /// Until the first node of a biome is picked: the line of the run's Doctrine in the first biome,
    /// the biome's own line in the next ones.
    pub intro: Option<String>,
    /// In a challenge: giving up is a loss.
    pub give_up: Option<String>,
    /// While points wait, or with a first piece: the button to the traveler's page (else the run menu has it).
    pub traveler: Option<String>,
    /// Said while the run's first point waits, or while it owns its first piece of gear.
    pub first_hint: Option<String>,
    pub map: &'a Map,
    /// The enemy rank of each floor, bottom first.
    pub ranks: Vec<u32>,
    pub path: &'a [NodeRef],
    /// Where the run stands, if it can go on from there.
    pub at: Option<NodeRef>,
}

impl MapView<'_> {
    pub fn of(s: &Session) -> Option<MapView<'_>> {
        let run = s.flow.run()?;
        Some(MapView {
            title: s.say(Route::Choose),
            intro: intro(s, run),
            give_up: s
                .flow
                .in_challenge()
                .then(|| s.say(Challenge::GiveUpIsLoss)),
            traveler: match run.stats.points {
                0 => first_piece(run).then(|| s.say(Route::Traveler)),
                n => Some(s.say(Route::TravelerWaiting { n })),
            },
            first_hint: first_hint(s, run),
            ranks: (0..run.map.floors.len())
                .map(|floor| run.rank(&s.content, (floor, 0)))
                .collect(),
            map: &run.map,
            path: &run.path,
            at: run.at(),
        })
    }
}

/// The run owns a single piece of gear.
fn first_piece(run: &Run) -> bool {
    run.gear.worn.len() + run.gear.bag.len() == 1
}

fn first_hint(s: &Session, run: &Run) -> Option<String> {
    if first_point(run) {
        return Some(s.say(Route::TravelerFirstPoint));
    }
    if first_piece(run) {
        return Some(s.say(Route::TravelerFirstPiece));
    }
    let open = |stat| run.steps_reached(&s.content, stat) > 0;
    if run.branches.is_empty() && duel_core::run::Stat::ALL.into_iter().any(open) {
        return Some(s.say(Route::TravelerFirstBranch));
    }
    if first_elite(run) {
        return Some(s.say(Route::FirstElite));
    }
    first_rank(s, run).then(|| s.say(Route::FirstRank))
}

/// An elite is among the next nodes of the first biome.
fn first_elite(run: &Run) -> bool {
    let elite = |&n: &NodeRef| run.map.node(n).is_some_and(|n| n.kind == NodeKind::Elite);
    run.biome == 0 && run.choices().iter().any(elite)
}

/// The run has just passed its first chest: the first ranked enemies are next.
fn first_rank(s: &Session, run: &Run) -> bool {
    let chest = s.content.rules.map.chest_floor;
    run.biome == 0
        && run.at().is_some_and(|at| Some(at.0) == chest)
        && run
            .choices()
            .first()
            .is_some_and(|&n| run.rank(&s.content, n) > 0)
}

/// A point waits and none was ever placed.
fn first_point(run: &Run) -> bool {
    let stats = &run.stats;
    stats.points > 0 && stats.vigor + stats.focus + stats.memory == 0
}

fn intro(s: &Session, run: &Run) -> Option<String> {
    if !run.path.is_empty() {
        return None;
    }
    let (content, lang) = (&s.content, s.lang());
    let line = match run.biome {
        0 => content.archetype_intro(lang, content.archetype(&run.archetype)?)?,
        b => content.biome_intro(lang, content.biome(b)?)?,
    };
    Some(line.to_owned())
}

/// What a node tells of itself: title, small line, text.
pub type NodeAbout = [String; 3];

pub fn node_about(s: &Session, at: NodeRef) -> Option<NodeAbout> {
    let run = s.flow.run()?;
    let n = run.map.node(at)?;
    let enemy = s.content.enemy(&n.enemy);
    let name = s.voice().enemy_of(&n.enemy);
    let life = enemy.map_or(String::new(), |e| s.say(Hud::Life { n: e.life_points }));
    let say = |t: Route| s.say(t);
    let (title, line, body) = match n.kind {
        NodeKind::Fight => (name, life, ranked(s, run, at, say(Route::FightNode))),
        NodeKind::Elite => (name, life, worn(s, run, at, say(Route::EliteNode))),
        NodeKind::Boss => (name, life, worn(s, run, at, say(Route::BossNode))),
        NodeKind::Chest => (say(Route::ChestTitle), String::new(), say(Route::ChestBody)),
        NodeKind::Event => (say(Route::EventTitle), String::new(), say(Route::EventBody)),
        NodeKind::Rest => (say(Route::RestTitle), String::new(), say(Route::RestBody)),
        NodeKind::Reminder => (
            say(Route::ReminderTitle),
            String::new(),
            say(Route::ReminderBody),
        ),
    };
    Some([title, line, body])
}

/// `body` with the enemy's rank, then the piece of gear it wears.
fn worn(s: &Session, run: &Run, at: NodeRef, body: String) -> String {
    let body = ranked(s, run, at, body);
    let ids = run.enemy_gear(&s.content, at);
    let Some(piece) = ids.first().and_then(|id| s.content.piece(id)) else {
        return body;
    };
    let view = PieceView::of(s, piece);
    let wears = s.say(Route::Wears {
        name: view.name,
        effect: view.effect.unwrap_or_default(),
    });
    [body, wears].join(" ")
}

/// `body`, then the rank of the enemy there and what it adds.
fn ranked(s: &Session, run: &Run, at: NodeRef, body: String) -> String {
    let rank = run.rank(&s.content, at);
    let bonus = s.content.rules.ranks.bonus(rank);
    let what: Vec<String> = [
        (bonus.life_percent > 0).then_some(Route::RankLife {
            percent: bonus.life_percent,
        }),
        (bonus.attack > 0).then_some(Route::RankAttack { n: bonus.attack }),
        (bonus.pools_early > 0).then_some(Route::RankPools {
            n: bonus.pools_early,
        }),
    ]
    .into_iter()
    .flatten()
    .map(|t| s.say(t))
    .collect();
    if what.is_empty() {
        return body;
    }
    let what = what.join(", ");
    [body, s.say(Route::Rank { n: rank, what })].join(" ")
}
