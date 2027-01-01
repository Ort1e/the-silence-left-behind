//! Run scenarios: a rule of the run (the map, rewards, life between fights, rest sites, chests, events, powers,
//! unlocks, upgrades, the save) checked on a run, written `Run(...)` in a scenario file. A fight is not played:
//! `Win` and `Lose` end it as the fight scenarios have shown it can end. The player is `play.rs`, its checks
//! `expect.rs` and `map.rs`, the workshop's summary `show.rs`. Like a fight scenario, everything is named by kind or by id, never by index.

mod expect;
mod map;
mod play;
mod show;

pub(crate) use play::play_run;
pub use play::{Played, play_seed};
pub use show::show;

use crate::card::Rarity;
use crate::content::Content;
use crate::run::Stat;
use serde::Deserialize;

/// One rule of the run, checked on the run of each seed asked.
#[derive(Debug, Deserialize)]
#[serde(rename = "Run", deny_unknown_fields)]
pub struct RunScenario {
    /// The rule in one sentence, as a player would read it.
    pub rule: String,
    /// Where the reason for the rule is written (a design doc and its section), if anywhere.
    #[serde(default)]
    pub doc: String,
    /// The class played.
    #[serde(default = "super::dirgewrought")]
    pub class: String,
    /// The run's seed; with `seeds`, the first of them.
    #[serde(default = "one")]
    pub seed: u64,
    /// How many seeds, from `seed` on, the steps are played on: a rule that must hold on every map.
    #[serde(default = "one")]
    pub seeds: u64,
    /// The power ids the save has unlocked by wins (a new save: none).
    #[serde(default)]
    pub unlocked: Vec<String>,
    /// Ids of every Doctrine unlocked by wins, after the powers.
    #[serde(default)]
    pub doctrines: Vec<String>,
    /// Replaces `rules.doctrines` (the order of the classes) for this scenario only: a rule about a locked class.
    #[serde(default)]
    pub class_order: Option<Vec<String>>,
    /// Replaces `rules.doctrines_at_start` (the classes of a new save) for this scenario only.
    #[serde(default)]
    pub classes_at_start: Option<Vec<String>>,
    /// The class can't be played by this save: no run starts (then `steps` stay empty).
    #[serde(default)]
    pub refused: bool,
    /// Relics that exist only in this scenario, given to your class: `relics` can name them.
    #[serde(default)]
    pub test_relics: Vec<crate::content::RelicDef>,
    /// Relics the run owns from the start, besides the starter.
    #[serde(default)]
    pub relics: Vec<String>,
    /// Stat points the run holds to place from the start.
    #[serde(default)]
    pub points: u32,
    /// Gear the run owns from the start, by id: worn if its slot is empty, else in the bag.
    #[serde(default)]
    pub gear: Vec<String>,
    /// The pieces of the save's binder, each with its tempering.
    #[serde(default)]
    pub binder: Vec<(String, u8)>,
    /// The save's chosen starting loadout: worn at the start of the run.
    #[serde(default)]
    pub starting: Vec<String>,
    /// The difficulty level of the run.
    #[serde(default)]
    pub level: u32,
    /// Memory shards held from the start.
    #[serde(default)]
    pub shards: u32,
    /// What is done in the run and checked, in order.
    pub steps: Vec<RunStep>,
}

impl RunScenario {
    /// The content this scenario plays on: the real one, with its class overrides.
    pub fn content<'a>(&self, c: &'a Content) -> std::borrow::Cow<'a, Content> {
        let relics = self.test_relics.is_empty();
        if relics && self.class_order.is_none() && self.classes_at_start.is_none() {
            return std::borrow::Cow::Borrowed(c);
        }
        let mut own = c.clone();
        if let Some(a) = own.archetypes.iter_mut().find(|a| a.id == self.class) {
            a.relics.extend(self.test_relics.iter().cloned());
        }
        if let Some(order) = &self.class_order {
            own.rules.doctrines = order.clone();
        }
        if let Some(start) = &self.classes_at_start {
            own.rules.doctrines_at_start = start.clone();
        }
        std::borrow::Cow::Owned(own)
    }
}

fn one() -> u64 {
    1
}

/// A kind of node of the map, or a node by what it holds.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum Place {
    /// A fight node.
    Fight,
    /// An elite node.
    Elite,
    /// An event node (no fight).
    Event,
    /// A chest node (a relic).
    Chest,
    /// A rest site.
    Rest,
    /// A Reminder (shop).
    Reminder,
    /// The boss on top.
    Boss,
    /// The node of this enemy or event id.
    Named(String),
}

#[derive(Debug, Deserialize)]
pub enum RunStep {
    /// Go to a node of that kind among the next ones (the leftmost), and start it: a fight begins, an event shows
    /// its choices, a chest opens, a rest site asks.
    Go(Place),
    /// Climb until a node of that kind is among the next ones (not entered), going around elites when it can and through
    /// each node plainly: a
    /// fight won with no damage and no card taken, an event's choice that only gives life (or its first one that
    /// doesn't end the run), a chest opened, a rest taken.
    ClimbTo(Place),
    /// The fight is won with no damage taken.
    Win,
    /// The fight is won with these life points left.
    WinWith(i32),
    /// The fight is lost: the run ends.
    Lose,
    /// The reward cards taken, by id (none: `Take([])`).
    Take(Vec<String>),
    /// The first N cards of the offer taken, whatever they are.
    TakeFirst(usize),
    /// The event's choice (from 0).
    Choose(usize),
    /// The card an event asks for (to remove, or a staple to take).
    Pick(String),
    /// The first card of an event's offer (staples, Rare cards), whatever it is.
    PickFirst,
    /// At a rest site: life back.
    Rest,
    /// At a rest site: pick a card of the deck to swap, by id (the offer is then drawn).
    Swap(String),
    /// At a rest site, once a card is picked: take the card in this slot of the offer (from 0) in its place.
    SwapSlot(usize),
    /// At a rest site: back from the offer to the card list, or from the card list to the choice.
    Back,
    /// Leave the chest, the rest site or the event (at a chest: the offered relic is refused).
    Leave,
    /// At an open chest: keep the relic it offers.
    TakeRelic,
    /// The boss's upgrade taken, by the id of the upgraded card.
    Upgrade(String),
    /// The powers brought to the next fights.
    Equip(Vec<String>),
    /// The power the next fights start on.
    StartOn(String),
    /// A stat point placed.
    Raise(Stat),
    /// The branch of an owned power chosen; `None`: back to its root.
    Branch(String, Option<Stat>),
    /// The piece in this slot of a boss's offer (from 0); `Leave` takes none.
    TakeGear(usize),
    /// A piece of the bag worn.
    Wear(String),
    /// A worn piece put in the bag.
    TakeOff(String),
    /// At the Reminder: buys the piece of gear on sale.
    BuyGear,
    /// At the Reminder: sells a piece of the bag.
    SellGear(String),
    /// The game is closed and opened again: the run is saved and read back.
    Reload,
    /// The game is closed at the next node of that kind, before it ends, then opened again.
    ReloadInside(Place),
    /// The step can be done now (not done).
    Can(Box<RunStep>),
    /// The step can't be done now.
    Cannot(Box<RunStep>),
    /// What must be true now; only the fields given are checked.
    Expect(Box<RunExpect>),
    /// At the Reminder: buys the card on this shelf (from 0).
    BuyCard(usize),
    /// At the Reminder: buys the relic on sale.
    BuyRelic,
    /// At the Reminder: pays to remove this card, by id.
    RemoveForShards(String),
    /// What the run's map must be like.
    Map(Box<MapExpect>),
}

/// Where the run is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum RunAt {
    /// On the map, choosing the next node.
    Map,
    /// In a fight.
    Fight,
    /// Choosing the card reward.
    Reward,
    /// At an open chest.
    Chest,
    /// At a rest site.
    Rest,
    /// In an event.
    Event,
    /// In a Reminder (shop).
    Shop,
    /// Choosing a boss upgrade.
    Upgrade,
    /// Choosing a boss's piece of gear.
    Gear,
    /// The run is won.
    Won,
    /// The run is lost.
    Lost,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RunExpect {
    /// Where the run is.
    pub at: Option<RunAt>,
    /// The id of the biome the run is in (`data/biomes.ron`).
    pub biome: Option<String>,
    /// The floor of the current node, from 1 at the bottom.
    pub floor: Option<usize>,
    /// The kinds of the next nodes, as a set.
    pub next: Option<Vec<Place>>,
    /// How many next nodes there are.
    pub choices: Option<usize>,
    /// The enemy rank of the next nodes (they share a floor).
    pub rank: Option<u32>,
    /// The life points the next fight starts with.
    pub start_life: Option<i32>,
    /// Cards in the run's deck (Vestiges included), and cards not in it.
    pub deck_has: Vec<String>,
    /// Cards that must not be in the run's deck.
    pub deck_lacks: Vec<String>,
    /// How many cards the run's deck holds (Vestiges included).
    pub deck_size: Option<usize>,
    /// How many relics the run owns.
    pub relics: Option<usize>,
    /// The memory shards held.
    pub shards: Option<u32>,
    /// The pieces worn, as a set.
    pub worn: Option<Vec<String>>,
    /// The pieces in the bag, as a set.
    pub bag: Option<Vec<String>>,
    /// The run's Vigor, Focus and Memory, gear and sets counted.
    pub stats: Option<(i32, i32, i32)>,
    /// Pieces the run adds to the binder, at least these, each with its tempering.
    pub records: Option<Vec<(String, u8)>>,
    /// How many pieces are on offer, the run's first or a boss's (0: none).
    pub gear_offered: Option<usize>,
    /// Stat points to place.
    pub points: Option<u32>,
    /// The maximum life.
    pub max_life: Option<i32>,
    /// The energy the next fight starts with.
    pub fight_energy: Option<u32>,
    /// What removing a card at a Reminder costs now.
    pub removal_price: Option<u32>,
    /// The powers owned, as a set.
    pub powers: Option<Vec<String>>,
    /// The powers brought to the next fight, as a set.
    pub equipped: Option<Vec<String>>,
    /// The power the next fight starts on.
    pub starts_on: Option<String>,
    /// The powers the next fight plays as a branch, as a set.
    pub branches: Option<Vec<(String, Stat)>>,
    /// The card reward on offer.
    pub offer: Option<OfferExpect>,
    /// The cards a rest site offers for the swapped one.
    pub swap_offer: Option<SwapExpect>,
    /// The upgrades on offer after the boss.
    pub upgrades: Option<usize>,
    /// The cards that can be removed (at a rest site or by an event): these ids are not among them.
    pub not_removable: Vec<String>,
    /// These ids are among the cards that can be removed.
    pub removable: Vec<String>,
    /// What the run's win unlocks for the save, by id (`None`: nothing).
    pub unlocks: Option<Option<String>>,
}

/// What a rest site's swap offers for the card `like`: 1 to `at_most` different cards, none of them `like`, all of its
/// rarity and deck (main or extra), none Unique.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SwapExpect {
    pub like: String,
    pub at_most: usize,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct OfferExpect {
    /// How many cards are offered.
    pub size: Option<usize>,
    /// No card more than this many times.
    pub at_most_copies: Option<usize>,
    /// No card of these rarities (`Common`, `Uncommon`, `Rare`, `Unique`).
    pub no_rarity: Vec<Rarity>,
    /// No Vestige.
    pub no_extra: bool,
    /// Every card is of the run's class.
    pub own_class: bool,
}

/// The shape of the map, checked on every path from the bottom to the boss.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MapExpect {
    /// Floors below the boss.
    pub floors: Option<usize>,
    /// Every node of this floor (from 1) is a chest.
    pub chest_floor: Option<usize>,
    /// Every node of this floor (from 1) is a rest site.
    pub rest_floor: Option<usize>,
    /// One boss alone on top, linked from every node of the floor below it.
    pub boss_on_top: bool,
    /// Every path meets this many fights and events, between the two numbers.
    pub fights: Option<(usize, usize)>,
    /// Every path meets this many events, between the two numbers.
    pub events: Option<(usize, usize)>,
    /// Every path meets this many Reminders (shops), between the two numbers.
    pub reminders: Option<(usize, usize)>,
    /// Every path meets exactly one chest and one rest site.
    pub one_chest_one_rest: bool,
    /// No path meets an enemy twice (the boss aside), nor an event twice.
    pub no_enemy_twice: bool,
    /// No path meets an event twice.
    pub no_event_twice: bool,
    /// Each step moves at most one column.
    pub one_column_steps: bool,
    /// Another class, or anything done in the run, gives the same map: it comes from the seed alone.
    pub seed_alone: bool,
}
