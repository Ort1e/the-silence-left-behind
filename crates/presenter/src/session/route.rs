//! The route of a record: its run replayed from what was done in it (`TrailStep`), without playing the fights. For each
//! biome, the map and the way taken; for each stop, what it changed.

use super::changes::{Was, more};
use super::{Screen, Session};
use crate::text::Challenge as Text;
use crate::text::Route as Words;
use duel_core::Content;
use duel_core::mirror::{Choice, TrailStep};
use duel_core::run::challenge::{Record, Stamp};
use duel_core::run::{Map, NodeKind, NodeRef, Run};

/// The route screen.
pub struct RouteView {
    /// Mirror Bot's route, not the player's.
    pub bot: bool,
    /// The biomes reached.
    pub legs: Vec<Leg>,
    /// The one shown, and the stop picked on it.
    pub leg: usize,
    pub stop: Option<usize>,
}

/// One biome of a route.
pub struct Leg {
    pub biome: usize,
    pub map: Map,
    /// The nodes visited, bottom first.
    pub path: Vec<NodeRef>,
    /// What happened at each of them, in the same order.
    pub stops: Vec<RouteStop>,
}

pub struct RouteStop {
    pub node: NodeRef,
    /// Where going there is in the trail.
    pub at: usize,
    /// Did the fight there end, and well?
    pub won: Option<bool>,
    /// Ids of the cards, relics and powers gained there, and of the cards removed.
    cards: Vec<String>,
    relics: Vec<String>,
    powers: Vec<String>,
    removed: Vec<String>,
    /// Life points on arriving and on leaving.
    life: (i32, i32),
}

/// Writes in the last stop what the run is now more than it `was`.
fn leave(c: &Content, run: &Run, legs: &mut [Leg], was: Option<Was>) {
    let stop = legs.last_mut().and_then(|l| l.stops.last_mut());
    let (Some(stop), Some(was)) = (stop, was) else {
        return;
    };
    let now = Was::of(c, run);
    stop.cards = more(&now.deck, &was.deck);
    stop.removed = more(&was.deck, &now.deck);
    stop.relics = more(&now.relics, &was.relics);
    stop.powers = more(&now.powers, &was.powers);
    stop.life = (was.life, now.life);
}

fn walk(c: &Content, record: &Record, trail: &[TrailStep]) -> Result<Vec<Leg>, String> {
    let mut run = Run::new_with(c, &record.archetype, record.seed, &record.unlocks)?;
    let mut legs: Vec<Leg> = Vec::new();
    let mut was = None;
    for (at, step) in trail.iter().enumerate() {
        let to = match step {
            TrailStep::Do(Choice::Node(node)) => Some(*node),
            _ => None,
        };
        if to.is_some() {
            leave(c, &run, &mut legs, was.take());
            if legs.last().is_none_or(|l| l.biome != run.biome) {
                legs.push(Leg {
                    biome: run.biome,
                    map: run.map.clone(),
                    path: Vec::new(),
                    stops: Vec::new(),
                });
            }
            was = Some(Was::of(c, &run));
        }
        step.apply(c, &mut run)?;
        let Some(leg) = legs.last_mut() else {
            continue;
        };
        if let Some(node) = to {
            leg.path.clone_from(&run.path);
            leg.stops.push(RouteStop {
                node,
                at,
                won: None,
                cards: Vec::new(),
                relics: Vec::new(),
                powers: Vec::new(),
                removed: Vec::new(),
                life: (0, 0),
            });
        }
        if let (TrailStep::Fought { won, .. }, Some(stop)) = (step, leg.stops.last_mut()) {
            stop.won = Some(*won);
        }
    }
    leave(c, &run, &mut legs, was);
    Ok(legs)
}

impl Session {
    /// Adds a step to the trail of the player's run, while it is raced.
    pub(super) fn trace(&mut self, step: TrailStep) {
        if !self.mirror.detached() {
            self.flow.add_step(step);
        }
    }

    /// The trail of a side of the record opened, if it can be replayed: only with the data it was played on.
    fn trail_of(&self, bot: bool) -> Option<&[TrailStep]> {
        let record = &self.flow.challenge_over()?.record;
        let shown = !bot || self.shows_mirror();
        let trail = if bot {
            &record.mirror_trail
        } else {
            &record.trail
        };
        let replays = shown && record.stamp == Stamp::now(&self.content) && !trail.is_empty();
        replays.then_some(trail.as_slice())
    }

    /// Can the route of this side be shown?
    pub fn has_route(&self, bot: bool) -> bool {
        self.trail_of(bot).is_some()
    }

    /// Shows the route of a side, on its first biome.
    pub fn open_route(&mut self, bot: bool) {
        let (Some(over), Some(trail)) = (self.flow.challenge_over(), self.trail_of(bot)) else {
            return;
        };
        match walk(&self.content, &over.record, trail) {
            Ok(legs) => {
                self.mirror.show_route(Some(RouteView {
                    bot,
                    legs,
                    leg: 0,
                    stop: None,
                }));
                self.error = None;
                self.screen = Screen::Route;
            }
            Err(e) => self.error = Some(e),
        }
    }

    pub fn close_route(&mut self) {
        self.mirror.show_route(None);
        self.screen = Screen::ChallengeOver;
    }

    /// What the stop picked is, then what happened there.
    pub fn stop_lines(&self) -> Vec<String> {
        let Some((leg, stop)) = self.mirror.picked_stop() else {
            return vec![self.say(Text::PickStop)];
        };
        let (c, voice) = (&self.content, self.voice());
        let Some(n) = leg.map.node(stop.node) else {
            return Vec::new();
        };
        let name = match n.kind {
            NodeKind::Fight | NodeKind::Boss => c
                .enemy(&n.enemy)
                .map_or_else(|| n.enemy.clone(), |e| voice.enemy(e)),
            NodeKind::Chest => self.say(Words::ChestTitle),
            NodeKind::Event => c.event(&n.event).map_or_else(
                || self.say(Words::EventTitle),
                |e| c.event_name(self.lang(), e).to_owned(),
            ),
            NodeKind::Rest => self.say(Words::RestTitle),
            NodeKind::Reminder => self.say(Words::ReminderTitle),
        };
        let mut lines = vec![self.say(Text::StopFloor { n: stop.node.0 + 1 }), name];
        if matches!(n.kind, NodeKind::Fight | NodeKind::Boss) {
            lines.push(self.say(match stop.won {
                Some(true) => Text::FightWon,
                Some(false) => Text::FightLost,
                None => Text::FightLeft,
            }));
        }
        let before = lines.len();
        let cards = stop.cards.iter().map(|id| voice.card_called(id));
        let relics = stop.relics.iter();
        let relics = relics.map(|id| c.cards.languages.relic_name(self.lang(), id).to_owned());
        let powers = stop.powers.iter().map(|id| voice.power_of(id));
        let gained: Vec<String> = cards.chain(relics).chain(powers).collect();
        if !gained.is_empty() {
            let list = gained.join(", ");
            lines.push(self.say(Text::Gained { list }));
        }
        if !stop.removed.is_empty() {
            let removed: Vec<String> = stop
                .removed
                .iter()
                .map(|id| voice.card_called(id))
                .collect();
            let list = removed.join(", ");
            lines.push(self.say(Text::Removed { list }));
        }
        let (from, to) = stop.life;
        if from != to {
            lines.push(self.say(Text::LifeChange { from, to }));
        }
        if lines.len() == before && stop.won.is_none() {
            lines.push(self.say(Text::NothingChanged));
        }
        lines
    }
}
