//! The fight scenario file format: the board, the steps, the moves and the checks.

use crate::content::Pool;
use crate::run::Stat;
use serde::Deserialize;

/// One rule, checked on one board.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    /// The rule in one sentence, as a player would read it.
    pub rule: String,
    /// Where the rule is written: a doc path and its section.
    pub doc: String,
    /// The enemy fought (its life points, its cards' owner).
    #[serde(default = "ringborn")]
    pub against: String,
    /// Your class (its starter, powers and relics). Left out: the first Doctrine, Dirgewrought.
    #[serde(default = "dirgewrought")]
    pub class: String,
    /// Who takes the first turn. With `Enemy`, the board is placed at the start of your first turn, after the
    /// enemy's (which played its real pools on an empty board, then was cleared: cards, life and fatigue).
    #[serde(default = "player")]
    pub first: Side,
    #[serde(default = "one")]
    /// The fight's seed: it fixes the random draws (the starter shuffled, the enemy's picks).
    pub seed: u64,
    /// Power ids of the loadout (empty: the run's starting powers).
    #[serde(default)]
    pub powers: Vec<String>,
    /// The powers played as one of their branches: `[("overture", Focus)]`.
    #[serde(default)]
    pub branches: Vec<(String, Stat)>,
    /// Relic ids.
    #[serde(default)]
    pub relics: Vec<String>,
    /// Pieces of gear you wear, by id.
    #[serde(default)]
    pub gear: Vec<String>,
    /// Pieces the enemy wears.
    #[serde(default)]
    pub enemy_gear: Vec<String>,
    /// Cards that exist only in this scenario, written as in `data/` (a word no card of `data/` uses yet). Their names
    /// are their ids.
    #[serde(default)]
    pub test_cards: Vec<crate::CardDef>,
    /// Relics that exist only in this scenario, given to your class: `relics` can name them.
    #[serde(default)]
    pub test_relics: Vec<crate::content::RelicDef>,
    #[serde(default)]
    /// The cards in place when the steps begin.
    pub board: Board,
    /// What the enemy plays on each of its turns: one card per list makes its turn exact. Left out: nothing.
    #[serde(default)]
    pub enemy_turn: Pool,
    /// Instead of `enemy_turn`: its 3 pools, by phase of the fight (turns 1–3, 4–6, 7 on).
    #[serde(default)]
    pub enemy_pools: Option<[Pool; 3]>,
    /// How the enemy goes through those pools, in place of the `rotation` of its definition.
    #[serde(default)]
    pub enemy_rotation: Option<crate::content::Rotation>,
    /// Its `last_act_at_once` is on, whatever its definition says (The Tragedy's is off).
    #[serde(default)]
    pub enemy_last_act_at_once: bool,
    /// A fight on a floor below the run's chest (`Setup::before_chest`).
    #[serde(default)]
    pub before_chest: bool,
    /// The enemy's rank (`Setup::enemy_rank`).
    #[serde(default)]
    pub enemy_rank: u32,
    /// The fight as it was dealt, for the rules of its start: no board is placed (`board` must be left out), the
    /// hands, life points and field spells stay as the fight's opening made them; with `first: Enemy`, its first
    /// turn played its real pools. The enemy's later turns play `enemy_turn` as usual.
    #[serde(default)]
    pub opening: bool,
    /// The moves and checks, in order.
    pub steps: Vec<ScenarioStep>,
}

/// The class a scenario (and a dev tool) plays when it names none.
pub const DEFAULT_CLASS: &str = "dirgewrought";
/// The enemy a scenario (and a dev tool) fights when it names none.
pub const DEFAULT_ENEMY: &str = "ringborn";

fn ringborn() -> String {
    DEFAULT_ENEMY.into()
}

pub(crate) fn dirgewrought() -> String {
    DEFAULT_CLASS.into()
}

fn player() -> Side {
    Side::Player
}

fn one() -> u64 {
    1
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Side {
    /// You take the first turn.
    Player,
    /// The enemy takes the first turn.
    Enemy,
}

/// The board the fight starts from, on a quiet fight: empty zones, hand, graveyard and banished cards.
#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Board {
    /// Your side.
    pub player: Cards,
    /// The enemy's side.
    pub enemy: Cards,
}

/// Monster zones fill from the left: `monsters`, then `defense`, then `face_down`. Spell/trap zones the same way:
/// `spells`, then `set`. A card placed here counts as set before the fight: a set trap works from the first enemy turn.
#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Cards {
    /// Cards in the hand.
    pub hand: Vec<String>,
    /// Face-up, attack position.
    pub monsters: Vec<String>,
    /// Face-up, defense position.
    pub defense: Vec<String>,
    /// Set face-down, defense position.
    pub face_down: Vec<String>,
    /// Face-up in the spell/trap zones (continuous spells).
    pub spells: Vec<String>,
    /// Traps set face-down in the spell/trap zones.
    pub set: Vec<String>,
    /// Equip spells, face-up after `spells` and `set`, each on a monster of the same side: `[("equip", "monster")]`
    /// (the first monster of that id).
    pub equips: Vec<(String, String)>,
    /// Counters on a face-up spell or the field spell of this side: `[("rb_overgrown_ring", 3)]`.
    pub counters: Vec<(String, u32)>,
    /// The materials an Effigy of this side keeps: `[("evening_verse", ["knight", "sexton"])]`.
    pub materials: Vec<(String, Vec<String>)>,
    /// Monsters of this side that can't attack in their side's next turn (an effect held them).
    pub held: Vec<String>,
    /// The field spell.
    pub field: Option<String>,
    /// Cards in the graveyard, the last one on top.
    pub graveyard: Vec<String>,
    /// Banished cards.
    pub banished: Vec<String>,
    /// The Vestiges. Left out: the starter's.
    pub extra: Option<Vec<String>>,
    /// The whole deck, top card last. Left out: the starter deck, shuffled.
    pub deck: Option<Vec<String>>,
    /// Life points (left out: the fight's starting life).
    pub life: Option<i32>,
    /// Power energy (player only).
    pub energy: Option<u32>,
}

/// A move of the player, by card id. Compared with each legal action named the same way.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum ScenarioMove {
    /// Normal summon from the hand, tributing these monsters of your field; `defense: true` in defense position.
    Summon {
        card: String,
        #[serde(default)]
        tributes: Vec<String>,
        #[serde(default)]
        defense: bool,
    },
    /// A spell from the hand.
    Spell {
        card: String,
        #[serde(default)]
        target: Option<Aim>,
    },
    /// Set a trap from the hand.
    Set(String),
    /// The effect of a card in your graveyard (it is banished).
    Graveyard {
        card: String,
        #[serde(default)]
        target: Option<Aim>,
    },
    /// Vestiges summons, with monsters of your field as materials.
    Cortege {
        card: String,
        materials: Vec<String>,
    },
    /// Effigy summon from the Vestiges, with monsters of your field as materials (they stay beneath it).
    Effigy {
        card: String,
        materials: Vec<String>,
    },
    /// The ignition or quick effect of your monster on the field.
    Effect {
        card: String,
        #[serde(default)]
        target: Option<Aim>,
    },
    /// Use the current power.
    Power {
        #[serde(default)]
        target: Option<Aim>,
    },
    /// After a power: the next one, by power id.
    NextPower(String),
    /// `target`: an enemy monster; none attacks directly.
    Attack {
        attacker: String,
        #[serde(default)]
        target: Option<String>,
    },
    /// Turn your monster on the field to the other battle position.
    Position(String),
    /// Discard down to the hand limit.
    Discard(String),
    /// End your turn.
    EndTurn,
    /// Activate your set trap (in a response window) or quick-play spell.
    Trap(String),
    /// The same, aimed at a card (Curtain Call destroys the one chosen).
    TrapAt { card: String, target: Aim },
    /// In a response window: let it go on.
    Pass,
    /// A trigger question: use it (with its target), or not.
    Use {
        /// Which one, when several wait.
        #[serde(default)]
        card: Option<String>,
        #[serde(default)]
        target: Option<Aim>,
    },
    /// A trigger question: don't use it.
    Decline,
    /// The deck card an effect takes.
    Pick(String),
    /// The hand card discarded to pay a cost.
    Pay(String),
    /// The option of the enemy's effect you take (from 0).
    Choose(usize),
    /// A card that pays a cost you choose how to pay (from a pile, or your monster on the field).
    PayWith(String),
    /// Reprise: one more banished card to shuffle into the deck.
    Recycle(String),
    /// Reprise: shuffle the ones picked, no more.
    StopRecycling,
    /// The battle position of your special summon as it resolves.
    SummonPosition {
        card: String,
        #[serde(default)]
        defense: bool,
    },
}

/// What an effect targets.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum Aim {
    /// Your monster.
    Own(String),
    /// An enemy card on the field: monster or spell/trap.
    Enemy(String),
    /// The enemy's field spell.
    EnemyField,
    /// A card in a pile (a graveyard card, a banished card).
    Card(String),
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum ScenarioStep {
    /// The move is legal, and is played.
    Do(ScenarioMove),
    /// The move is legal now (not played).
    Can(ScenarioMove),
    /// The move is not legal now.
    Cannot(ScenarioMove),
    /// Exactly these moves are legal now, no other (order doesn't matter).
    Legal(Vec<ScenarioMove>),
    /// What must be true now. Only the fields given are checked.
    Expect(Box<Expect>),
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Expect {
    /// What your side must show.
    pub player: Seen,
    /// What the enemy's side must show.
    pub enemy: Seen,
    /// The player's turn number.
    pub turn: Option<u32>,
    /// The phase of the turn.
    pub phase: Option<PhaseName>,
    /// A response window is open (`true`) or not.
    pub window: Option<bool>,
    /// How many links the chain has.
    pub links: Option<usize>,
    /// A question is open (`true`) or not.
    pub prompt: Option<bool>,
    /// The id of the current power.
    pub power: Option<String>,
    /// The fight is over: `Won` or `Lost`; `Going`: not over.
    pub outcome: Option<End>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum PhaseName {
    /// The turn's start: draw and start-of-turn effects.
    Start,
    /// Summons, spells and effects.
    Main,
    /// Once a monster has attacked: only attacks and ending the turn.
    Battle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum End {
    /// The enemy's life points reached 0.
    Won,
    /// Yours reached 0.
    Lost,
    /// The fight isn't over.
    Going,
}

/// Lists are compared as sets of copies: their order doesn't matter.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Seen {
    /// The cards in the hand.
    pub hand: Option<Vec<String>>,
    /// How many cards are in the hand (when which ones depends on the shuffle).
    pub hand_size: Option<usize>,
    /// Every monster on the field, any position.
    pub monsters: Option<Vec<String>>,
    /// The monsters in defense position (face-up or face-down).
    pub defense: Option<Vec<String>>,
    /// The face-down monsters.
    pub face_down: Option<Vec<String>>,
    /// The monsters whose effects are negated.
    pub negated: Option<Vec<String>>,
    /// The ATK of these monsters on the field, with every bonus (the first one of that id).
    pub atk: Vec<(String, i32)>,
    /// The DEF of these monsters on the field (the first one of that id).
    pub def: Vec<(String, i32)>,
    /// Every card in the spell/trap zones and the field zone, face-up or not.
    pub spell_traps: Option<Vec<String>>,
    /// The cards in the graveyard.
    pub graveyard: Option<Vec<String>>,
    /// The banished cards.
    pub banished: Option<Vec<String>>,
    /// How many cards are left in the deck.
    pub deck_size: Option<usize>,
    /// Life points.
    pub life: Option<i32>,
    /// The fatigue counter (each empty draw adds one).
    pub fatigue: Option<u32>,
    /// Power energy (yours).
    pub energy: Option<u32>,
}
