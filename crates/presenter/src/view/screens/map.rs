//! The run's map.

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
    pub map: &'a Map,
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
            map: &run.map,
            path: &run.path,
            at: run.at(),
        })
    }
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

/// An enemy's name, or its id if it is unknown.
pub fn enemy_name(s: &Session, id: &str) -> String {
    let enemy = s.content.enemy(id);
    enemy.map_or(id.to_owned(), |e| s.voice().enemy(e))
}

/// What a node tells of itself: title, small line, text.
pub type NodeAbout = [String; 3];

pub fn node_about(s: &Session, at: NodeRef) -> Option<NodeAbout> {
    let n = s.flow.run()?.map.node(at)?;
    let enemy = s.content.enemy(&n.enemy);
    let name = enemy_name(s, &n.enemy);
    let life = enemy.map_or(String::new(), |e| s.say(Hud::Life { n: e.life_points }));
    let say = |t: Route| s.say(t);
    let (title, line, body) = match n.kind {
        NodeKind::Fight => (name, life, say(Route::FightNode)),
        NodeKind::Boss => (name, life, say(Route::BossNode)),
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
