//! The choices before a run or a fight: class and seed, and for a single fight the enemy, the reward
//! cards added to the starter and the power loadout.

use super::{Screen, Session};
use crate::view::{AddCardView, reward_cards};
use duel_core::card::Action;
use duel_core::describe::{actions_text, capitalize};
use duel_core::lang::Language;
use duel_core::rng::mix;
use duel_core::{Content, Lang, Setup};

pub struct PowerChoice {
    pub id: String,
    pub name: String,
    pub actions: Vec<Action>,
    /// Its own energy cost, if it has one.
    pub cost: Option<u32>,
    pub basic: bool,
    pub on: bool,
}

impl PowerChoice {
    pub fn text(&self, l: &Language) -> String {
        capitalize(&actions_text(l, &self.actions))
    }

    /// Every power of the class, those of `on` ticked.
    pub fn all(c: &Content, archetype: &str, on: &[String]) -> Vec<PowerChoice> {
        let powers = c.archetype(archetype).map(|a| &a.powers);
        powers
            .into_iter()
            .flatten()
            .map(|p| PowerChoice {
                id: p.id.clone(),
                name: c.power_name(Lang::En, p).to_owned(),
                actions: p.actions.clone(),
                cost: p.cost,
                basic: p.basic,
                on: on.contains(&p.id),
            })
            .collect()
    }

    /// The id of the one of `powers` the fight starts on, `marked` or by default.
    pub(super) fn starting<'a>(powers: &'a [PowerChoice], marked: Option<&str>) -> Option<&'a str> {
        let on = powers.iter().filter(|p| p.on);
        let loadout: Vec<(&str, bool)> = on.map(|p| (p.id.as_str(), p.basic)).collect();
        duel_core::starting_power(&loadout, marked)
    }
}

pub struct SetupState {
    pub archetype: String,
    pub enemy: String,
    pub seed: String,
    pub rewards: Vec<(AddCardView, bool)>,
    pub powers: Vec<PowerChoice>,
    /// The id of the power marked to start the fight.
    pub start: Option<String>,
    pub error: Option<String>,
    /// The difficulty level chosen; `None`: the highest open.
    pub level: Option<u32>,
}

impl SetupState {
    pub fn new(c: &Content, seed: u64) -> SetupState {
        let first = c
            .rules
            .doctrines
            .first()
            .or(c.archetypes.first().map(|a| &a.id));
        let archetype = first.cloned().unwrap_or_default();
        let enemy = c.enemies.first().map_or(String::new(), |e| e.id.clone());
        let mut s = SetupState {
            archetype,
            enemy,
            seed: seed.to_string(),
            rewards: Vec::new(),
            powers: Vec::new(),
            error: None,
            start: None,
            level: None,
        };
        s.load_archetype(c);
        s
    }

    /// Reward cards and powers of the selected archetype, with the starting powers ticked.
    pub fn load_archetype(&mut self, c: &Content) {
        self.rewards = reward_cards(c, &self.archetype)
            .into_iter()
            .map(|r| (r, false))
            .collect();
        let Some(a) = c.archetype(&self.archetype) else {
            self.powers.clear();
            return;
        };
        self.powers = PowerChoice::all(c, &self.archetype, &a.starting_powers());
        self.start = None;
        self.level = None;
    }

    pub fn seed(&self) -> Option<u64> {
        self.seed.trim().parse().ok()
    }

    /// The fight setup the screen describes (a front end always steps the enemy turn).
    pub fn to_setup(&self) -> Setup {
        let first_power = PowerChoice::starting(&self.powers, self.start.as_deref());
        Setup {
            remove: Vec::new(),
            gear: Vec::new(),
            enemy_gear: Vec::new(),
            add: self
                .rewards
                .iter()
                .filter(|(_, on)| *on)
                .map(|(r, _)| r.id.clone())
                .collect(),
            powers: self
                .powers
                .iter()
                .filter(|p| p.on)
                .map(|p| p.id.clone())
                .collect(),
            relics: Vec::new(),
            branches: Vec::new(),
            first_power: first_power.map(str::to_owned),
            player_first: None,
            player_life: None,
            max_life: None,
            start_energy: 0,
            stepping: true,
            // A single fight is not part of a run: all three pools.
            before_chest: false,
            pools_before_chest: None,
            enemy_life_percent: None,
            enemy_rank: 0,
            pool_turns: None,
        }
    }
}

/// The seeds nobody chose: short enough to be copied by hand.
const DRAWN_SEEDS: u64 = 10_000_000_000;

impl Session {
    /// Tests: seeds nobody chose count 1, 2, 3… and the clock is not read, so a test plays the same every time.
    pub fn set_steady(&mut self) {
        self.steady = Some(0);
        if self.screen == Screen::Menu {
            self.seed = 1;
            self.setup.seed = "1".to_owned();
        }
        self.mirror.set_inline();
    }

    /// A seed nobody chose: the clock's, or the next of a steady session.
    pub fn draw_seed(&mut self) -> u64 {
        match &mut self.steady {
            Some(n) => {
                *n += 1;
                *n
            }
            None => clock_seed(),
        }
    }
}

/// A seed nobody chose. Mixed, so two seeds drawn one after the other have nothing in common.
pub fn clock_seed() -> u64 {
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(1, |d| seed_at(d.as_micros() as u64))
}

fn seed_at(micros: u64) -> u64 {
    mix(micros) % DRAWN_SEEDS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawn_seeds_differ_everywhere() {
        let now = 1_795_600_000_000_000;
        // A browser's clock may only count milliseconds.
        for step in [1, 1_000, 1_000_000] {
            let seeds: Vec<u64> = (0..100).map(|i| seed_at(now + i * step)).collect();
            assert!(seeds.iter().all(|s| *s < DRAWN_SEEDS));
            let starts: std::collections::HashSet<u64> =
                seeds.iter().map(|s| s / 1_000_000).collect();
            assert!(starts.len() > 90, "only the last digits change: {seeds:?}");
        }
    }
}
