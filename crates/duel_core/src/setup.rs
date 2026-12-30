//! Setting up a fight: the player's deck, powers and relics against an enemy, or two enemies.

use crate::card::CardId;
use crate::content::{ArchetypeDef, Content, PowerDef, RelicDef, Stat};
use crate::game::{Game, PlayerSetup};
use serde::{Deserialize, Serialize};

/// What the player brings to a fight beyond the starter deck: built by `run::Run` from the
/// run's rewards, or by hand (the setup screen's single fight, `devtools sim --add/--powers`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Setup {
    /// Card ids added to the starter: main deck cards and Vestiges (sorted by kind).
    pub add: Vec<String>,
    /// Card ids taken out of the deck (one copy each).
    pub remove: Vec<String>,
    /// Power ids, 1 to `rules.energy.loadout` of them; empty = the run's starting powers (the basic one).
    pub powers: Vec<String>,
    /// The powers played as one of their branches, by id; one of a power not brought does nothing.
    pub branches: Vec<(String, Stat)>,
    /// Relic ids (the run's relics).
    pub relics: Vec<String>,
    /// Pieces of gear the player wears, by id: their effects and their sets' work in the fight (their stats are
    /// already in the fields below).
    pub gear: Vec<String>,
    /// Pieces the enemy wears (an elite's or a boss's signature).
    pub enemy_gear: Vec<String>,
    /// The power that starts active (`starting_power`); `None` (sims, tests), or one not in `powers`, decides at
    /// random.
    pub first_power: Option<String>,
    /// `None` decides at random from the seed.
    pub player_first: Option<bool>,
    /// Starting life points; `None` = `rules.player_life_points` (a run lowers it).
    pub player_life: Option<i32>,
    /// The most life the player heals to; `None` = `rules.player_life_points`.
    pub max_life: Option<i32>,
    /// The power energy the fight starts with (a run's Focus).
    pub start_energy: u32,
    /// Run the enemy turn one `Game::step()` at a time (the front end).
    pub stepping: bool,
    /// A fight on a floor below the run's chest: the enemy plays only its first pools
    /// (`pools_before_chest`).
    pub before_chest: bool,
    /// The pools played below the chest floor (the run's biome's); `None` = `Content::home_pools_before_chest`.
    pub pools_before_chest: Option<usize>,
    /// Enemy turns per pool (the run's biome's `pool_turns`); `None` = the biome that lists the enemy first.
    pub pool_turns: Option<u32>,
    /// The percent of its life points the enemy starts with (the biome's `enemy_life_curve`, `Run::enemy_life_percent`);
    /// `None` = 100%.
    pub enemy_life_percent: Option<u32>,
    /// The enemy's rank (`rules.ranks`, `Run::rank`); 0: as its file says.
    pub enemy_rank: u32,
}

/// The power a fight starts on: the `marked` one if it is brought, else the basic one, else the first. `loadout`:
/// the powers brought, each with whether it is the basic one.
pub fn starting_power<'a>(loadout: &[(&'a str, bool)], marked: Option<&str>) -> Option<&'a str> {
    let marked = loadout.iter().find(|(id, _)| Some(*id) == marked);
    let basic = loadout.iter().find(|(_, basic)| *basic);
    marked.or(basic).or(loadout.first()).map(|(id, _)| *id)
}

/// A fight with an archetype's starter deck against an enemy.
/// `player_first: None` decides at random from the seed.
pub fn fight(
    c: &Content,
    archetype: &str,
    enemy: &str,
    seed: u64,
    player_first: Option<bool>,
) -> Result<Game, String> {
    let setup = Setup {
        player_first,
        ..Setup::default()
    };
    fight_with(c, archetype, enemy, seed, &setup)
}

/// A fight with the starter deck plus `setup`'s reward cards and power loadout.
pub fn fight_with(
    c: &Content,
    archetype: &str,
    enemy: &str,
    seed: u64,
    setup: &Setup,
) -> Result<Game, String> {
    let a = c
        .archetype(archetype)
        .ok_or(format!("unknown archetype '{archetype}'"))?;
    let e = c.enemy(enemy).ok_or(format!("unknown enemy '{enemy}'"))?;
    let (deck, extra) = decks(c, a, setup)?;
    let powers = loadout(c, a, setup)?;
    let mut relics = relics_of(c, archetype, setup)?;
    for id in setup.gear.iter().chain(&setup.enemy_gear) {
        c.piece(id).ok_or(format!("unknown piece '{id}'"))?;
    }
    relics.extend(c.gear_perks(&setup.gear));
    let enemy_perks = c.gear_perks(&setup.enemy_gear);
    let mut enemy_def = e.clone();
    if let Some(pct) = setup.enemy_life_percent {
        enemy_def.life_points = enemy_def.life_points * pct as i32 / 100;
    }
    let ranked = c.rules.ranks.bonus(setup.enemy_rank);
    enemy_def.life_points = enemy_def.life_points * (100 + ranked.life_percent) as i32 / 100;
    Ok(Game::new(
        c.rules.clone(),
        c.cards.clone(),
        enemy_def,
        seed,
        PlayerSetup {
            deck,
            extra,
            first_power: setup
                .first_power
                .as_ref()
                .and_then(|id| powers.iter().position(|p| &p.id == id)),
            powers,
            relics,
            enemy_perks,
            player_first: setup.player_first,
            life_points: setup.player_life,
            max_life: setup.max_life,
            energy: setup.start_energy,
            stepping: setup.stepping,
            last_pool: match setup
                .pools_before_chest
                .or_else(|| c.home_pools_before_chest(&e.id))
            {
                Some(n) if setup.before_chest => Some(n.saturating_sub(1)),
                _ => None,
            },
            pool_turns: Some(setup.pool_turns.unwrap_or_else(|| c.home_pool_turns(&e.id))),
            enemy_attack: ranked.attack,
            pools_early: ranked.pools_early,
        },
    ))
}

/// The main and Vestiges: the starter, with `setup`'s cards added and removed.
fn decks(
    c: &Content,
    a: &ArchetypeDef,
    setup: &Setup,
) -> Result<(Vec<CardId>, Vec<CardId>), String> {
    let mut deck = c.expand(&a.starter.main);
    let mut extra = c.expand(&a.starter.extra);
    for id in &setup.add {
        let card = c.cards.find(id).ok_or(format!("unknown card '{id}'"))?;
        let d = c.cards.get(card);
        if d.draft {
            return Err(format!("'{id}' is a draft card"));
        }
        if d.kind.is_vestige() {
            extra.push(card);
        } else {
            deck.push(card);
        }
    }
    for id in &setup.remove {
        let card = c.cards.find(id).ok_or(format!("unknown card '{id}'"))?;
        let pile = if c.cards.get(card).kind.is_vestige() {
            &mut extra
        } else {
            &mut deck
        };
        let i = pile.iter().position(|&x| x == card);
        pile.remove(i.ok_or(format!("no '{id}' left to remove"))?);
    }
    if extra.len() > c.rules.deck.vestiges_max {
        return Err(format!(
            "the Vestiges have {} cards (max {})",
            extra.len(),
            c.rules.deck.vestiges_max
        ));
    }
    Ok((deck, extra))
}

/// The powers of the loadout: `setup`'s, else the run's starting ones.
fn loadout(c: &Content, a: &ArchetypeDef, setup: &Setup) -> Result<Vec<PowerDef>, String> {
    let size = c.rules.energy.loadout;
    let ids = if setup.powers.is_empty() {
        a.starting_powers()
    } else {
        setup.powers.clone()
    };
    if ids.len() > size {
        return Err(format!("pick at most {size} powers, not {}", ids.len()));
    }
    let mut powers = Vec::new();
    for id in &ids {
        let p = a
            .powers
            .iter()
            .find(|p| &p.id == id)
            .ok_or(format!("unknown power '{id}'"))?;
        if powers.iter().any(|x: &PowerDef| x.id == p.id) {
            return Err(format!("power '{id}' picked twice"));
        }
        powers.push(match setup.branches.iter().find(|(b, _)| b == id) {
            Some((_, stat)) => p
                .branched(*stat)
                .ok_or(format!("power '{id}' has no {stat:?} branch"))?,
            None => p.clone(),
        });
    }
    Ok(powers)
}

fn relics_of(c: &Content, archetype: &str, setup: &Setup) -> Result<Vec<RelicDef>, String> {
    let mut relics: Vec<RelicDef> = Vec::new();
    for id in &setup.relics {
        let r = c
            .relic(archetype, id)
            .ok_or(format!("unknown relic '{id}'"))?;
        if !r.implemented() {
            return Err(format!("'{id}' is a draft relic"));
        }
        if relics.iter().any(|x| x.id == r.id) {
            return Err(format!("relic '{id}' picked twice"));
        }
        relics.push(r.clone());
    }
    Ok(relics)
}

/// An enemy-vs-enemy fight: `a` plays the player side, `b` the enemy side. It runs to the end
/// (or to the turn limit, then `outcome` stays `None`).
pub fn versus(c: &Content, a: &str, b: &str, seed: u64) -> Result<Game, String> {
    let a = c.enemy(a).ok_or(format!("unknown enemy '{a}'"))?;
    let b = c.enemy(b).ok_or(format!("unknown enemy '{b}'"))?;
    Ok(Game::versus(
        c.rules.clone(),
        c.cards.clone(),
        a.clone(),
        b.clone(),
        seed,
    ))
}
