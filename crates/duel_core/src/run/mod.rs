//! A run (docs/design/game-design.md, "Run structure"): a seeded map of fights and events, a
//! card reward after each win, a relic from the chest floor, rest sites, the deck carried from fight to fight
//! and a starting life that shrinks with the damage taken.
//! No UI: the front end and tests drive it.

mod action;
mod binder;
mod biome;
pub mod challenge;
mod chest;
pub mod daily;
mod deck;
mod event;
mod gear;
pub mod map;
pub mod matchup;
mod met;
pub mod mirror;
mod power;
pub use power::Branches;
mod relics;
mod remove;
mod rest;
pub mod reward;
mod save;
pub mod sensible;
mod shards;
mod shop;
mod stats;
mod swap;
pub mod unlock;
mod upgrade;

pub use action::{Choice, TrailStep};
pub use binder::{Binder, MAX_TEMPER, Pieces, Start, record};
pub use event::{EventState, EventStep, Gain, Risk};
pub use gear::{Gear, Spoils};
pub use map::{Map, Node, NodeKind, NodeRef};
pub use rest::RestStep;
pub use save::RunSave;
pub use shop::{Refusal, Shelf, ShopStock};
pub use stats::{Stat, Stats};
pub use unlock::{Unlock, next_unlock, playable_doctrines};

use crate::Setup;
use crate::card::CardId;
use crate::content::Content;
use crate::game::{Game, Outcome};
use crate::rng::{Rng, mix};
use reward::take_rewards;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// A node on a floor below the chest: its fight plays fewer of the enemy's pools (`Setup::before_chest`).
pub fn before_chest(c: &Content, node: NodeRef) -> bool {
    c.rules.map.chest_floor.is_some_and(|chest| node.0 < chest)
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum RunState {
    /// Pick the next node (`Run::choices`).
    #[default]
    Map,
    /// A fight is on: report its end with `Run::finish`.
    Fight,
    /// The card reward offer: take cards with `Run::take`.
    Reward(Vec<CardId>),
    /// The boss's pieces of gear: take one or none with `Run::take_gear`.
    Gear(Vec<String>),
    /// A chest was opened: the relic offered (`None` if none was left). `Run::take_chest_relic` keeps it, `Run::leave_chest` goes on.
    Chest(Option<String>),
    /// A Reminder (shop): `Run::buy_card`, `buy_relic`, `buy_removal`, then `Run::leave_reminder` goes on.
    Shop(ShopStock),
    /// A rest site. `Run::rest` or `Run::prepare`, then `Run::leave_rest` goes on.
    Rest(RestStep),
    /// An event. `Run::choose_event`, then `Run::leave_event` goes on.
    Event(EventState),
    /// A boss is beaten: the upgrades offered. `Run::upgrade` takes one, then the next biome or the run is won.
    Upgrade(Vec<CardId>),
    Won,
    Lost,
}

/// Serialized by `Run::save` only, on the map; read back by `RunSave::restore`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Run {
    pub archetype: String,
    pub seed: u64,
    pub(crate) rng: Rng,
    /// Index in `data/biomes.ron` of the biome the run is in; `map` is its map.
    #[serde(default)]
    pub biome: usize,
    pub map: Map,
    /// The nodes visited, bottom first; the last one is the current or last node.
    pub path: Vec<NodeRef>,
    /// Reward cards taken so far, added to the starter deck.
    pub cards: Vec<String>,
    /// Starter cards removed from the deck (a removed reward card just leaves `cards`).
    pub removed: Vec<String>,
    /// Owned powers (the run starts with the basic one).
    pub powers: Vec<String>,
    /// The powers the save had unlocked when the run began: what an event's `UnlockPower` can give.
    #[serde(default)]
    pub unlockable: Vec<String>,
    /// The owned powers brought to the next fight (`Run::equip`), kept from fight to fight.
    pub equipped: Vec<String>,
    /// The power that was active when the last fight ended, or marked since (`start_on`): the next fight starts on
    /// it (if still equipped).
    #[serde(default)]
    pub last_power: Option<String>,
    /// The branch chosen for each power that has one (`Run::choose_branch`).
    #[serde(default)]
    pub branches: Branches,
    /// Vigor, Focus, Memory and the points to place.
    #[serde(default)]
    pub stats: Stats,
    /// The pieces worn and the bag.
    #[serde(default)]
    pub gear: Gear,
    /// The difficulty level (`rules.ranks.levels` at most).
    #[serde(default)]
    pub level: u32,
    /// Memory shards held: won by fights and events, spent at the Reminder.
    #[serde(default)]
    pub shards: u32,
    /// Cards removed at the Reminder so far: each one raises the next removal's price.
    #[serde(default)]
    pub removals_paid: u32,
    /// Owned relic ids, in the order found.
    pub relics: Vec<String>,
    /// What events did to the next enemy's life, in percent (`EventOutcome::NextFight`). The next fight uses it up.
    #[serde(default)]
    pub next_enemy_life: i32,
    /// The next fight's starting life points (`rules.player_life_points` at the start).
    pub start_life: i32,
    /// Ids of the cards of no Doctrine the player saw on the enemy's side (`Run::meet`).
    #[serde(default)]
    pub met: BTreeSet<String>,
    /// A resumed run that had already gone to this node: the only choice (`RunSave::commit`).
    #[serde(default)]
    committed: Option<NodeRef>,
    /// A console command changed this run (`win`, `give`): it unlocks, reveals and records nothing.
    #[serde(default)]
    pub cheated: bool,
    /// Always `Map` in a save.
    #[serde(skip)]
    pub state: RunState,
}

impl Run {
    /// A run with nothing unlocked (the class's `unlocked_at_start` powers only), of any class: what tests and
    /// measures start from.
    pub fn new(c: &Content, archetype: &str, seed: u64) -> Result<Run, String> {
        Run::of_any_class(c, archetype, seed, &[])
    }

    /// A run of a save that has `unlocked` these: it starts with the starting powers, and events can give the
    /// unlocked ones (with the class's `unlocked_at_start`). Refused for a class that save can't play.
    pub fn new_with(
        c: &Content,
        archetype: &str,
        seed: u64,
        unlocked: &[Unlock],
    ) -> Result<Run, String> {
        let playable = unlock::playable_doctrines(c, unlocked);
        if c.archetype(archetype).is_some() && !playable.iter().any(|d| d == archetype) {
            return Err(format!("archetype '{archetype}' is not unlocked"));
        }
        Run::of_any_class(c, archetype, seed, unlocked)
    }

    /// `new_with` without asking whether the class is unlocked: a recorded run played again, or a measure.
    pub fn of_any_class(
        c: &Content,
        archetype: &str,
        seed: u64,
        unlocked: &[Unlock],
    ) -> Result<Run, String> {
        let a = c
            .archetype(archetype)
            .ok_or(format!("unknown archetype '{archetype}'"))?;
        let map = Map::generate(c, seed)?;
        // Mixed twice: not the map's sequence.
        let rng = Rng::new(mix(mix(seed)));
        Ok(Run {
            archetype: archetype.to_owned(),
            seed,
            rng,
            biome: 0,
            map,
            path: Vec::new(),
            cards: Vec::new(),
            removed: Vec::new(),
            powers: a.starting_powers(),
            unlockable: unlock::unlocked_powers(c, archetype, unlocked),
            equipped: a
                .starting_powers()
                .into_iter()
                .take(c.rules.energy.loadout)
                .collect(),
            last_power: None,
            branches: Branches::new(),
            relics: (!a.starter_relic.is_empty())
                .then(|| a.starter_relic.clone())
                .into_iter()
                .collect(),
            stats: Stats::default(),
            gear: Gear::default(),
            level: 0,
            shards: 0,
            next_enemy_life: 0,
            removals_paid: 0,
            start_life: c.rules.player_life_points,
            cheated: false,
            met: BTreeSet::new(),
            committed: None,
            state: RunState::Map,
        })
    }

    /// Restarts the rng from the node alone (its floor of the whole run and its column): what the node offers
    /// doesn't depend on the nodes visited before. Called on arrival, before any draw.
    pub(crate) fn scope(&mut self, node: NodeRef) {
        self.rng = self.rng_at(node);
    }

    /// The rng the draws of `node` start from.
    fn rng_at(&self, node: NodeRef) -> Rng {
        let at = mix(self.seed ^ mix(self.run_floor(node.0) as u64 + 1)) ^ mix(node.1 as u64 + 1);
        Rng::new(mix(mix(at)))
    }

    /// Nodes the player can go to now (none unless the state is `Map`).
    pub fn choices(&self) -> Vec<NodeRef> {
        if self.state != RunState::Map {
            return Vec::new();
        }
        if let Some(node) = self.committed {
            return vec![node];
        }
        self.linked()
    }

    /// The nodes the map links to from here.
    fn linked(&self) -> Vec<NodeRef> {
        match self.at() {
            None => (0..self.map.floors[0].len()).map(|i| (0, i)).collect(),
            Some(at) => self
                .map
                .node(at)
                .map(|n| n.next.iter().map(|&i| (at.0 + 1, i)).collect())
                .unwrap_or_default(),
        }
    }

    /// The seed `enter(node)` gives its fight (the run's rng is not moved): a fight can be replayed from its setup.
    pub fn next_fight_seed(&self, node: NodeRef) -> u64 {
        self.rng_at(node).next_u64()
    }

    /// What the fight of `node` is started with.
    pub fn fight_setup(&self, c: &Content, node: NodeRef, stepping: bool) -> Setup {
        Setup {
            add: self.cards.clone(),
            remove: self.removed.clone(),
            powers: self.equipped.clone(),
            branches: self.active_branches(c),
            relics: self.relics.clone(),
            gear: self.gear.worn.clone(),
            enemy_gear: self.enemy_gear(c, node),
            first_power: self.starting_power(c),
            // The fight seed decides, so the fights before don't change who starts.
            player_first: None,
            player_life: Some(self.start_life),
            max_life: Some(self.max_life(c)),
            start_energy: self.start_energy(c),
            stepping,
            before_chest: before_chest(c, node),
            enemy_life_percent: self.enemy_life_percent(c, node),
            pool_turns: c.biome(self.biome).map(|b| b.pool_turns),
            pools_before_chest: c
                .biome(self.biome)
                .and_then(|b| b.pools_before_chest)
                .or(c.rules.map.pools_before_chest),
            enemy_rank: self.rank(c, node),
        }
    }

    /// The rank of the enemy of `node`, in the current biome (`rules.ranks`).
    pub fn rank(&self, c: &Content, node: NodeRef) -> u32 {
        let ranks = &c.rules.ranks;
        let elite = match self.map.node(node) {
            Some(n) if n.kind == NodeKind::Elite => ranks.elite,
            _ => 0,
        };
        ranks.rank(self.biome, !before_chest(c, node), self.level) + elite
    }

    /// The percent of its life points the enemy of `node` starts with: the current biome's curve at that floor (not
    /// for the boss), then what events did to it (`None` = 100%).
    pub fn enemy_life_percent(&self, c: &Content, node: NodeRef) -> Option<u32> {
        let boss = self
            .map
            .node(node)
            .is_some_and(|n| n.kind == NodeKind::Boss);
        let biome = c.biome(self.biome)?;
        let curve = if boss {
            100
        } else {
            biome.enemy_life_percent(node.0)
        };
        // An enemy always has some life.
        let events = (100 + self.next_enemy_life).max(10).unsigned_abs();
        let pct = curve * events / 100;
        (pct != 100).then_some(pct)
    }

    /// Goes to `node` and starts its fight with the run's deck and equipped powers.
    /// `stepping`: run the enemy turn one `Game::step()` at a time (the front end).
    pub fn enter(&mut self, c: &Content, node: NodeRef, stepping: bool) -> Result<Game, String> {
        if !self.choices().contains(&node) {
            return Err(format!("node {node:?} can't be reached from here"));
        }
        let Some(n) = self.map.node(node) else {
            return Err(format!("no node {node:?}"));
        };
        match n.kind {
            NodeKind::Chest => return Err("a chest has no fight: use open_chest".to_owned()),
            NodeKind::Event => return Err("an event has no fight: use open_event".to_owned()),
            NodeKind::Rest => return Err("a rest site has no fight: use open_rest".to_owned()),
            NodeKind::Reminder => {
                return Err("a Reminder has no fight: use open_reminder".to_owned());
            }
            NodeKind::Fight | NodeKind::Elite | NodeKind::Boss => {}
        }
        let enemy = n.enemy.clone();
        let setup = self.fight_setup(c, node, stepping);
        self.scope(node);
        let seed = self.rng.next_u64();
        let game = crate::fight_with(c, &self.archetype, &enemy, seed, &setup)?;
        self.go_to(node);
        self.state = RunState::Fight;
        Ok(game)
    }

    /// Notes the power active at the end of the fight, to start the next one on it.
    fn remember_power(&mut self, power: Option<String>) {
        if power.is_some() {
            self.last_power = power;
        }
    }

    /// Ends the current fight, the one way to: the power active at its end starts the next one on it, then the
    /// fight finishes. `life_left`: the player's life points at the end.
    pub fn end_fight(
        &mut self,
        c: &Content,
        outcome: Outcome,
        life_left: i32,
        power: Option<String>,
    ) -> Result<(), String> {
        self.remember_power(power);
        self.finish(c, outcome, life_left)
    }

    /// Finishes the fight `end_fight` remembered the power of: a loss ends the run, a boss offers an upgrade
    /// (then the next biome, or the run is won after the last boss), any other win a card reward; a won fight
    /// lowers the next starting life by `rules.life.loss_percent` of the damage taken.
    fn finish(&mut self, c: &Content, outcome: Outcome, life_left: i32) -> Result<(), String> {
        if self.state != RunState::Fight {
            return Err("no fight to finish".to_owned());
        }
        self.next_enemy_life = 0;
        self.gear.spoils = None;
        let boss = self
            .at()
            .and_then(|at| self.map.node(at))
            .is_some_and(|n| n.kind == NodeKind::Boss);
        if outcome == Outcome::Won {
            let s = &c.rules.shards;
            let found = self.roll_shards(if boss { s.per_boss } else { s.per_fight });
            self.gain_shards(c, found);
            self.count_won_fight(c);
            self.take_spoils(c);
            if boss {
                self.temper_worn(1);
                self.see_signature(c);
            }
        }
        self.state = match outcome {
            Outcome::Lost => RunState::Lost,
            Outcome::Won if boss => self.upgrade_offer(c)?,
            Outcome::Won => {
                let damage = (self.start_life - life_left.max(0)).max(0);
                let loss = damage * self.loss_percent(c) as i32 / 100;
                self.start_life -= loss;
                self.start_life = (self.start_life + self.heal_after_win(c)).min(self.max_life(c));
                self.reward_state(c)?
            }
        };
        Ok(())
    }

    /// Takes the reward cards in `slots` of the offer (none is fine), then back to the map.
    pub fn take(&mut self, c: &Content, slots: &[usize]) -> Result<(), String> {
        let RunState::Reward(offer) = &self.state else {
            return Err("no reward to take".to_owned());
        };
        let taken = take_rewards(offer, slots, &self.reward_rules(c))?;
        self.gain_cards(c, &taken);
        self.state = RunState::Map;
        Ok(())
    }

    fn go_to(&mut self, node: NodeRef) {
        self.path.push(node);
        self.committed = None;
    }

    /// The current or last node; `None` before the first one.
    pub fn at(&self) -> Option<NodeRef> {
        self.path.last().copied()
    }

    /// Floors cleared so far (the boss floor counts once won).
    pub fn floors_cleared(&self) -> usize {
        match (&self.state, self.at()) {
            (_, None) => 0,
            (RunState::Fight | RunState::Lost, Some(at)) => at.0,
            (_, Some(at)) => at.0 + 1,
        }
    }
}
