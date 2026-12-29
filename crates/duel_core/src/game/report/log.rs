//! The log of a fight: one entry per line, ids and numbers only. `describe` words them when they are read.
//!
//! Not `GameEvent`: events are recorded only in stepping mode, the log always.

use crate::card::{Action, CardId};
use crate::game::{Game, GameEvent, Outcome, Who};
use std::sync::OnceLock;

/// One line of the log. A "side" is the player or the enemy; relics, powers and enemies go by their id.
#[derive(Debug, Clone)]
pub(crate) enum LogEntry {
    // The fight and its turns.
    FightBegins {
        enemy: String,
        life: i32,
    },
    VersusBegins {
        a: String,
        a_life: i32,
        b: String,
        b_life: i32,
    },
    StartsHurt {
        life: i32,
    },
    YouGoFirst,
    EnemyGoesFirst,
    GoesFirst {
        who: Who,
    },
    YourTurn {
        turn: u32,
    },
    SideTurn {
        who: Who,
        turn: u32,
    },
    LastActNow,
    NextAct {
        who: Who,
    },
    BoardPlaced,
    Ended(Outcome),
    // Life, cards in hand and powers.
    Damage {
        who: Who,
        amount: i32,
        left: i32,
    },
    LifePaid {
        who: Who,
        amount: i32,
        left: i32,
    },
    Recovers {
        who: Who,
        gain: i32,
    },
    Fatigue {
        why: Shortage,
        count: u32,
    },
    Mulligan,
    DiscardDownTo {
        limit: usize,
    },
    FirstPower {
        power: String,
    },
    NextPower {
        power: String,
    },
    UsesPower {
        power: String,
    },
    // A side does something with a card.
    Card {
        who: Who,
        deed: Deed,
        card: CardId,
    },
    SetsCard {
        who: Who,
    },
    SetsMonster {
        who: Who,
    },
    SetsFromPool {
        who: Who,
    },
    Trap {
        who: Who,
        card: CardId,
    },
    Equips {
        who: Who,
        equip: CardId,
        card: CardId,
    },
    Recycled {
        who: Who,
        count: u8,
    },
    Chose {
        caster: Who,
        option: Box<Action>,
        pick: Option<CardId>,
    },
    Attacks {
        who: Who,
        card: CardId,
        target: Option<Public>,
    },
    // What happens to a card of a side, or to a card alone.
    Side {
        who: Who,
        card: CardId,
        fate: Fate,
    },
    About {
        card: CardId,
        note: Note,
    },
    Returns {
        who: Who,
        card: Public,
        to: Back,
    },
    Held {
        card: Public,
        this_turn: bool,
        turns: u8,
    },
    Protects {
        who: Who,
        protector: CardId,
        card: Public,
    },
    Detaches {
        who: Who,
        card: CardId,
        material: CardId,
    },
    Unequips {
        who: Who,
        card: CardId,
        equip: CardId,
    },
    ReturnBoost {
        source: CardId,
        card: CardId,
        amount: i32,
    },
    AttackNegated,
    NoLongerHappens,
    /// The link numbered `number`, in a chain of two or more, resolves (`card: None`: your power).
    Resolves {
        number: usize,
        who: Who,
        card: Option<CardId>,
        negated: bool,
    },
    /// A relic or a piece of gear of `who` acts.
    Relic {
        who: Who,
        relic: String,
        did: RelicDid,
    },
}

/// What a side does with a card.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Deed {
    Activate,
    ActivateEffect,
    Tribute,
    Banish,
    Detach,
    DiscardAsCost,
    ShuffleBack,
    Attach,
    AddToHand,
    AddBanishedToHand,
    SetFromDeck,
    SetFromGraveyard,
    SendFromDeck,
    SendFromPool,
    Keep,
    BanishFromDeck,
    BanishFromPool,
    BanishFromGraveyard { as_material: bool },
    AccordSummon,
    CortegeSummon,
    EffigySummon,
    Amalgamate,
}

/// What happens to a card of a side.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Fate {
    Summoned { tag_in: bool, defense: bool },
    Switches { attack: bool },
    Emerges,
    TurnsUp,
    TurnedDown,
    Destroyed { banished: bool },
    Banished,
    TagsOut,
    Tributed,
    Replaced,
    AlreadyInPlay,
    UsedAsMaterial,
    UsedFromPool,
}

/// What a line says of one card.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Note {
    AttackPrice,
    AttackerDestroyed,
    NegatesAttack,
    CannotAttackThisTurn,
    AtkHalved,
    Gains(i32),
    Burns,
    Acts,
    /// Banished from the top of a deck, or from a pool.
    Taken {
        from_pool: bool,
    },
    /// Milled from the top of a deck, or from a pool.
    Milled {
        from_pool: bool,
    },
    /// The opponent banished it from a graveyard.
    LeftGraveyard,
    SameSpot,
    EffectNegated,
    /// Its effects are negated while it is face-up.
    Negated,
    NegatesActivation,
    UsedInEnemyTurn,
    NotUsed,
    YouChooseCost,
    Picked,
    Drawn,
    YouDiscard,
    Eroded,
}

/// What a relic did.
#[derive(Debug, Clone)]
pub(crate) enum RelicDid {
    Weakens(i32),
    Sends {
        cards: Vec<CardId>,
        banished: bool,
    },
    Heals {
        gain: i32,
        left: i32,
    },
    LessDamage(i32),
    Draws(i32),
    Burns(i32),
    Sets(CardId),
    LessLife(i32),
    Boosts {
        card: CardId,
        amount: i32,
    },
    Energizes {
        amount: u32,
        energy: u32,
        max: u32,
    },
    /// This other side's monster has that much less ATK.
    Saps {
        card: CardId,
        amount: i32,
    },
    /// The other side's spell is negated.
    Negates(CardId),
    /// A piloted side's next pool comes at once.
    NextPool,
    /// A piloted side plays this many more spells or traps at its next turn.
    ExtraPlay(i32),
    /// Its monsters gain this much ATK until the end of the turn.
    Rallies(i32),
    Recovers(Vec<CardId>),
}

/// A monster as the other side reads it, when the line was noted.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Public {
    Card(CardId),
    FaceDown,
    EmptyZone,
}

/// Why a fatigue counter comes.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Shortage {
    EmptyDeck,
    NothingToBanish,
    NothingToMill,
    OutOfTime,
}

/// Where a returned card goes.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Back {
    Pool,
    Extra,
    Hand,
}

/// A line of the log: what happened, and its words once they have been read (`describe`).
#[derive(Debug, Clone)]
pub(crate) struct Noted {
    pub(crate) entry: LogEntry,
    pub(crate) said: OnceLock<String>,
}

impl From<LogEntry> for Noted {
    fn from(entry: LogEntry) -> Self {
        Noted {
            entry,
            said: OnceLock::new(),
        }
    }
}

impl Game {
    /// Adds a line to the log. A lookahead copy keeps none.
    pub(in crate::game) fn note(&mut self, entry: LogEntry) {
        if self.quiet {
            return;
        }
        self.recorder.log.push(entry.into());
        self.emit(GameEvent::Logged(self.recorder.log.len() - 1));
    }
}
