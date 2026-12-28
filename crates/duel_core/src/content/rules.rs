//! Engine and run numbers, from `data/rules.ron`.

use serde::{Deserialize, Serialize};

/// Power energy numbers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnergyRules {
    pub max: u32,
    /// Gained at the start of each of your turns.
    pub per_turn: u32,
    pub power_cost: u32,
    /// Most powers equipped before a fight.
    pub loadout: usize,
}

/// Engine numbers, from `data/rules.ron`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rules {
    /// Monster zones per side, and as many spell/trap zones.
    pub zones: usize,
    pub opening_hand: usize,
    /// An opening hand with no monster that needs no tribute is shuffled back into the deck and drawn again, once.
    #[serde(default)]
    pub mulligan: bool,
    /// At end of turn, discard down to this many cards.
    pub hand_limit: usize,
    pub player_life_points: i32,
    /// Damage per fatigue counter (counter 1 = x1, counter 2 = x2, ...).
    pub fatigue_damage: i32,
    /// A side with no deck (an enemy) whose pool is banished from (`BanishTopOfDeck`) takes a fatigue counter for each
    /// card taken once the cards taken reach the turn number times this percent (150: 1.5 a turn).
    pub pool_clock_percent: u32,
    /// Tributes a normal summon needs, by level. The highest matching `min_level` wins.
    pub tributes: Vec<TributeRule>,
    pub energy: EnergyRules,
    pub reward: RewardRules,
    pub flavor: FlavorRules,
    pub life: LifeRules,
    pub map: MapRules,
    pub shards: ShardRules,
    pub shop: ShopRules,
    pub deck: DeckRules,
    /// The playable Doctrines (archetype ids) in unlock order: the order of the class list.
    #[serde(default)]
    pub doctrines: Vec<String>,
    /// The Doctrines (a part of `doctrines`) a new save can play; the others are unlocked by a win.
    #[serde(default)]
    pub doctrines_at_start: Vec<String>,
}

/// The run map (docs/design/game-design.md, "Run structure").
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapRules {
    /// Floors before the boss.
    pub floors: usize,
    /// Columns a floor can hold.
    pub width: usize,
    /// Random paths walked from the bottom floor up; their cells become the nodes.
    pub paths: usize,
    /// The floor whose nodes are all chests (a relic, no fight); `None` = no chest.
    #[serde(default)]
    pub chest_floor: Option<usize>,
    /// The floor whose nodes are all rest sites (the one before the boss); `None` = none.
    #[serde(default)]
    pub rest_floor: Option<usize>,
    /// (min, max) events on every path; its other stops outside the chest and rest floors are fights.
    #[serde(default)]
    pub events: (usize, usize),
    /// (min, max) Reminders (shops) on every path, among the fights, never on the first floor. If no layout fits, the map has none.
    #[serde(default)]
    pub reminders: (usize, usize),
    /// Fights on the floors below the chest play only this many of the enemy's 3 pools (the last one allowed is
    /// kept for the rest of the fight); `None` = all 3. `Setup::before_chest`.
    #[serde(default)]
    pub pools_before_chest: Option<usize>,
}

/// Memory shards, the run's currency (docs/design/game-design.md, "Memory shards & the Reminder").
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShardRules {
    /// Won by beating a fight: (min, max), drawn from the run's seed.
    pub per_fight: (u32, u32),
    /// Won by beating a boss: (min, max).
    pub per_boss: (u32, u32),
}

/// The Reminder, the shop (docs/design/game-design.md, "Memory shards & the Reminder"). Prices are in memory shards.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShopRules {
    /// Cards of the class on the shelves.
    pub class_cards: usize,
    /// Neutral cards (the generic staples) on the shelves.
    pub neutral_cards: usize,
    /// A card's price by rarity: (common, uncommon, rare).
    pub card_price: (u32, u32, u32),
    /// A relic's price.
    pub relic_price: u32,
    /// Removing a card: (first price, rise after each removal of the run).
    pub removal_price: (u32, u32),
}

/// Shrinking starting life and rest sites (docs/design/game-design.md, "Run structure").
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifeRules {
    /// Percent of the damage taken in a won fight lost from the next fight's starting life.
    pub loss_percent: u32,
    /// Percent of `player_life_points` a rest site gives back (never above it).
    pub rest_percent: u32,
    /// Arriving in the next biome: the starting life goes up to this percent of `player_life_points` (100: full
    /// life; never lowered). A difficulty level can take it down.
    pub biome_heal_percent: u32,
}

/// Flavor texts (docs/lore/narrative.md, "Flavor text").
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlavorRules {
    /// How many the boss reveals, among the cards met in the run that belong to no Doctrine.
    pub boss_reveals: usize,
    /// How many more of the class played, in the order of its `story`.
    pub class_reveals: usize,
}

/// The card reward after a fight (docs/design/game-design.md, "Rewards & powers").
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewardRules {
    /// Cards shown.
    pub offered: usize,
    /// Cards the player takes.
    pub picks: usize,
    /// Most copies of one card in an offer.
    pub max_copies: usize,
    /// Cards a rest site's swap offers at most.
    pub swap_offered: usize,
    pub rarity_weights: RarityWeights,
}

/// Odds of each rarity for one offer slot (relative weights).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RarityWeights {
    pub common: u32,
    pub uncommon: u32,
    pub rare: u32,
}

/// Monsters of `min_level` or higher need `count` tributes to be normal summoned.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TributeRule {
    pub min_level: u8,
    pub count: usize,
}

impl Rules {
    /// How many monsters a normal summon of this level must tribute.
    pub fn tributes_for(&self, level: u8) -> usize {
        tributes_needed(&self.tributes, level)
    }
}

/// Tributes needed for a normal summon of this level under `rules`.
pub fn tributes_needed(rules: &[TributeRule], level: u8) -> usize {
    rules
        .iter()
        .filter(|t| level >= t.min_level)
        .map(|t| t.count)
        .max()
        .unwrap_or(0)
}

/// Deck-building limits checked by `devtools check`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeckRules {
    pub starter_main_size: usize,
    pub starter_max_distinct_monsters: usize,
    pub vestiges_max: usize,
    /// (min, max) cards in each enemy pool.
    pub pool_size: (usize, usize),
}
