//! The fight's data types: sides, zones, targets, actions, windows, steps.

use super::Perks;
use crate::card::{CardId, Filter, Trigger};
use crate::content::{PowerDef, RelicDef};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    Player,
    Enemy,
}

/// The part of a turn: its start (draw, start-of-turn effects), the main phase, the battle phase
/// (entered by the turn's first attack; no main phase after it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Start,
    Main,
    Battle,
}

impl Who {
    pub fn other(self) -> Who {
        match self {
            Who::Player => Who::Enemy,
            Who::Enemy => Who::Player,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Outcome {
    Won,
    Lost,
}

#[derive(Debug, Clone)]
pub struct FieldMonster {
    pub card: CardId,
    /// Given when it comes onto the field, never twice in a fight: a monster that left and one that came
    /// into its zone (even the same card) aren't the same monster.
    pub serial: u32,
    pub attack_position: bool,
    /// Set face-down (the Burrowers) or turned so (`FlipFaceDown`): no effect until it turns up.
    pub face_down: bool,
    /// Half-turn when it was set or turned face-down.
    pub set_half_turn: u32,
    pub atk_override: Option<i32>,
    pub def_override: Option<i32>,
    pub burn_on_destroy: i32,
    pub attacked: bool,
    pub battled: bool,
    /// Effigy materials attached to this monster (they go to the graveyard when it leaves the field).
    pub materials: Vec<CardId>,
    /// Can't attack this turn. Example: Oathbind on a special summon.
    pub cannot_attack: bool,
    /// Turns left it can't attack, from its side's next turn on: each turn start sets `cannot_attack` from it, then
    /// takes one off.
    pub cannot_attack_next: u8,
    /// Its second attack of the turn is used (monsters that attack twice).
    pub extra_attack_used: bool,
    /// ATK bonus to this monster until the end of the turn it was given in. Example: Hunter's Charm on the first
    /// summon each turn (`battle/a_bonus_for_this_turn_ends_with_it`).
    pub turn_boost: i32,
    /// ATK a piece of the other side took from it (`WeakenFirstSummon`), while it stays.
    pub atk_lost: i32,
    /// Summoned since its side's turn began: an Amalgam needs one material that isn't.
    pub fresh: bool,
    /// Can't change its battle position this turn: it was normal summoned or set, or has changed it already.
    pub position_fixed: bool,
    /// How many of its side's `turn_boosts` it no longer gets: those given before it was turned face-down.
    pub lost_boosts: usize,
    /// Its effects are negated (`NegateMonster`), until it leaves or is turned face-down.
    pub negated: bool,
    /// Its `WhenAttacked` effect has happened: once while it is face up.
    pub answered: bool,
}

impl FieldMonster {
    pub fn new(card: CardId, attack_position: bool) -> Self {
        FieldMonster {
            card,
            serial: 0,
            attack_position,
            face_down: false,
            set_half_turn: 0,
            atk_override: None,
            def_override: None,
            burn_on_destroy: 0,
            attacked: false,
            battled: false,
            materials: Vec::new(),
            cannot_attack: false,
            cannot_attack_next: 0,
            extra_attack_used: false,
            turn_boost: 0,
            atk_lost: 0,
            fresh: false,
            position_fixed: false,
            lost_boosts: 0,
            negated: false,
            answered: false,
        }
    }

    /// Its effects work: the one test before reading them from a monster on the field.
    pub(in crate::game) fn acts(&self) -> bool {
        !self.face_down && !self.negated
    }
}

#[derive(Debug, Clone)]
pub struct FieldSpellTrap {
    pub card: CardId,
    pub face_down: bool,
    /// Half-turn when it was set; a trap can't be used during that same half-turn.
    pub set_half_turn: u32,
    pub equipped_to: Option<usize>,
    pub counters: u32,
    /// Just activated, its link hasn't resolved: it isn't in force yet.
    pub waiting: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Side {
    pub life_points: i32,
    /// What this side heals up to (a piloted side: its `EnemyDef`'s life points instead).
    pub(crate) max_life: i32,
    /// The top of the deck is the end of the vector.
    pub deck: Vec<CardId>,
    pub hand: Vec<CardId>,
    pub graveyard: Vec<CardId>,
    pub banished: Vec<CardId>,
    /// Cards banished during the current turn; their banished-pile return effects wait until the next turn.
    pub(in crate::game) banished_this_turn: Vec<CardId>,
    pub vestiges: Vec<CardId>,
    pub monsters: Vec<Option<FieldMonster>>,
    pub spell_traps: Vec<Option<FieldSpellTrap>>,
    /// The field zone: always face-up.
    pub field_spell: Option<FieldSpellTrap>,
    pub fatigue: u32,
    /// Cards taken from this side's deck or pool by `BanishTopOfDeck` this fight.
    pub taken: u32,
    pub normal_summoned: bool,
    /// Power energy (player only).
    pub energy: u32,
    /// ATK bonuses to this side's matching monsters until the end of the turn they were given in (cleared when that
    /// turn ends). Examples: Crowd's Toll, Gilded Visor (`battle/a_turn_boost_ends_with_your_turn`).
    pub turn_boosts: Vec<(Filter, i32)>,
    /// Limited effects used this turn: the card name and the effect's place on the card (`limits.rs`).
    pub(in crate::game) used_once_per_turn: Vec<(CardId, usize)>,
    /// Relics and pieces of gear.
    pub(crate) perks: Perks,
    /// Cards whose once-per-fight effect was used.
    pub(in crate::game) used_once_per_fight: Vec<CardId>,
    /// A Cortege summon happened since your turn began: what "the first Cortege summon each turn" counts.
    /// Example: Broken Metronome (`powers/a_relic_on_the_first_cortege_each_turn`).
    pub(in crate::game) cortege_this_turn: bool,
    /// You summoned a monster this turn (yours or the enemy's, each starts afresh): what "the first summon each
    /// turn" counts. Example: Hunter's Charm (`battle/a_bonus_for_this_turn_ends_with_it`).
    pub(in crate::game) summoned_this_turn: bool,
    /// A monster of this side declared an attack this turn: what `OneAttacker` counts.
    pub(in crate::game) attack_declared: bool,
    /// Cards drawn that must be normal summoned (`MustNormalSummon`), one entry each, oldest first. Player only.
    pub(in crate::game) must_summon: Vec<CardId>,
}

impl Side {
    /// An empty side with `zones` monster zones and `zones` spell/trap zones.
    pub fn new(life_points: i32, zones: usize) -> Self {
        Side {
            life_points,
            max_life: life_points,
            monsters: vec![None; zones],
            spell_traps: vec![None; zones],
            ..Default::default()
        }
    }
    pub(in crate::game) fn free_monster_zone(&self) -> Option<usize> {
        self.monsters.iter().position(|m| m.is_none())
    }
    pub(in crate::game) fn free_spell_trap_zone(&self) -> Option<usize> {
        self.spell_traps.iter().position(|s| s.is_none())
    }
    pub(crate) fn on_field(&self, c: CardId) -> bool {
        self.monsters.iter().flatten().any(|m| m.card == c)
            || self.spell_traps.iter().flatten().any(|s| s.card == c)
            || self.field_spell.as_ref().is_some_and(|s| s.card == c)
    }
    /// The spells working from the field: face-up ones in the spell/trap zones, then the field spell.
    pub(crate) fn face_up_spells(&self) -> impl Iterator<Item = &FieldSpellTrap> {
        self.spell_traps
            .iter()
            .flatten()
            .filter(|s| !s.face_down)
            .chain(&self.field_spell)
    }
    /// The end of the turn they were given in: `turn_boosts` go.
    pub(in crate::game) fn clear_turn_boosts(&mut self) {
        self.turn_boosts.clear();
        for m in self.monsters.iter_mut().flatten() {
            m.lost_boosts = 0;
        }
    }
    pub(in crate::game) fn has_monsters(&self) -> bool {
        self.monsters.iter().any(Option::is_some)
    }
}

/// What a targeted effect picks: an enemy card on the field, or a card by id (in a pile).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// Your monster in this zone (an equip spell goes on it).
    OwnMonster(usize),
    EnemyMonster(usize),
    EnemySpellTrap(usize),
    EnemyField,
    Card(CardId),
}

impl Target {
    pub(in crate::game) fn card(t: Option<Target>) -> Option<CardId> {
        match t {
            Some(Target::Card(c)) => Some(c),
            _ => None,
        }
    }
}

/// A zone on one side of the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    Monster(usize),
    SpellTrap(usize),
    /// The field spell's.
    Field,
}

/// How a monster arrives on the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::game) enum How {
    Normal,
    /// A normal summon in defense position.
    NormalDefense,
    Special,
    /// A special summon the player chose to be in defense position.
    SpecialDefense,
    TagIn,
}

/// The player's starting state for one fight.
#[derive(Debug, Clone, Default)]
pub struct PlayerSetup {
    pub deck: Vec<CardId>,
    pub extra: Vec<CardId>,
    /// The power loadout (the first active one is picked at random).
    pub powers: Vec<PowerDef>,
    /// The slot of `powers` that starts active; `None` (or past the end) picks at random from the seed.
    pub first_power: Option<usize>,
    /// The run's relics (passive bonuses).
    pub relics: Vec<RelicDef>,
    /// What the enemy's pieces of gear do.
    pub enemy_perks: Vec<RelicDef>,
    /// `None` picks at random from the seed.
    pub player_first: Option<bool>,
    /// Starting life points; `None` = `rules.player_life_points` (a run lowers it).
    pub life_points: Option<i32>,
    /// The most life the player heals to; `None` = `rules.player_life_points`.
    pub max_life: Option<i32>,
    /// Power energy at the start.
    pub energy: u32,
    /// Run the enemy turn one `step()` at a time (the front end) instead of inside `apply`.
    pub stepping: bool,
    /// The last pool the enemy plays from (0 = the first); `None` = all of them (`Setup::before_chest`).
    pub last_pool: Option<usize>,
    /// Enemy turns per pool (its biome's `pool_turns`); `None` = 3.
    pub pool_turns: Option<u32>,
    /// ATK its rank adds to the enemy's monsters.
    pub enemy_attack: i32,
    /// Turns by which its rank brings the enemy's later pools forward.
    pub pools_early: u32,
}

/// What you are asked to answer: the last link of the chain, or what happened before it has any (an attack, one of
/// your monsters destroyed, an enemy monster special summoned).
/// While one is open, `legal_actions()` lists only the responses and `Pass`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Window {
    /// An enemy monster declared an attack (`target: None` = direct attack).
    Attack {
        attacker: usize,
        target: Option<usize>,
    },
    /// The enemy's effect of `card` is the last link.
    MonsterEffect {
        card: CardId,
        trigger: Trigger,
        /// `None`: it is banished (`OnBanished`).
        zone: Option<usize>,
    },
    /// Your monster `card` was just destroyed (in battle or by an effect): a trap that answers it may (Curtain Call).
    /// Opens only when such a trap is set.
    OwnDestroyed { card: CardId },
    /// The enemy just special summoned `card` in `zone` (never a normal summon, a tag-in or a set): a set trap or a
    /// Quick effect may answer. With a summon effect on the chain, you are asked about that link instead.
    OpponentSpecialSummoned { card: CardId, zone: usize },
    /// The last link is yours (`None`: your power) and the enemy passed: you may answer it yourself.
    OwnLink { card: Option<CardId> },
}

/// One step of enemy play the engine runs by itself (its turn, its monster effects). Steps wait
/// in a queue so the engine can stop at a response window and go on after the player's answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::game) enum QueuedStep {
    Begin(Who),
    /// The face-down monster in this zone emerges, if the turn's start makes it.
    Emerge(Who, usize),
    Summon(Who),
    /// A graveyard or Ignition effect, if one is usable.
    Ability(Who),
    /// An Accord summon, if the levels are on the field.
    Accord(Who),
    /// A Cortege summon, if the materials are on the field.
    Cortege(Who),
    /// An Effigy summon, if the materials are on the field (after the Cortege, so a new one can be used).
    Effigy(Who),
    /// A Quick effect of its monsters, if one is usable (the opponent can answer it).
    Quick(Who),
    /// One spell or trap from the pool, not one of each.
    SpellOrTrap(Who),
    /// The monster in this zone changes battle position, if that serves it (before the attacks).
    Position(Who, usize),
    Attack(Who, usize),
    TagOut(Who, usize),
    /// The second attack of a monster that attacks twice.
    ExtraAttack(Who, usize),
    End(Who),
    /// A boss's last act, started in the player's turn: it is playing (`PoolAi::active`).
    ActBegin(Who),
    /// A summon of that act, which doesn't change the phase the player is in.
    ActSummon(Who),
    /// The spell or trap of that act (its opening card).
    ActCard(Who),
    ActEnd(Who),
}
