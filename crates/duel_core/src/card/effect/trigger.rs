//! When an effect happens, which cards it can hit, what makes a monster emerge, what counts on a counter spell.

use duel_core_macros::Catalogue;
use serde::{Deserialize, Serialize};

/// When an effect happens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Catalogue)]
pub enum Trigger {
    /// When this monster is summoned (normal, special, Cortege...).
    OnSummon,
    /// Enemy only: when summoned by a tag-out.
    TagIn,
    /// Ignition effect: banish this card from the graveyard as the cost. A piloted side uses it in its turn.
    BanishFromGraveyard,
    /// A spell resolving when played from the hand.
    OnActivate,
    /// A set trap reacting to an enemy attack.
    WhenEnemyAttacks,
    /// A set trap reacting when the opponent activates a monster effect.
    WhenEnemyMonsterEffect,
    /// A set trap reacting when the opponent activates a spell from its hand (before it resolves).
    WhenEnemySpell,
    /// Always active while on the field.
    Continuous,
    /// A monster on the field, during your main phase (pay the `cost` first).
    Ignition,
    /// A face-up monster on the field, in its side's main phase, or in answer in the other side's turn (an attack, a
    /// monster effect, a special summon). Yours in a response window; the enemy's answer by themselves after its traps,
    /// aimed at the monster the event is about when they can hit it, and in its turn before the attacks (you can answer).
    Quick,
    /// Enemy only: when this face-down monster emerges (`CardDef::burrow`).
    OnEmerge,
    /// Enemy only, once per turn: when another monster of its side is summoned.
    OnAllySummoned,
    /// Enemy only, once per turn: when another monster of its side is destroyed.
    OnAllyDestroyed,
    /// Once per turn: when this card is banished, from anywhere (not by a relic at the fight's start). Yours asks
    /// you once the current resolution ends; the enemy's waits in its queue and never acts in the middle of a battle.
    OnBanished,
    /// Enemy only, once per turn: during its main phase, while this card is in its owner's banished cards, its
    /// effect can be activated (usually `ReturnBanished`: it special summons itself, if there is room). It cannot be
    /// used on the turn the card was banished. The enemy chooses the moment, like its other activated effects;
    /// nothing happens when the card is banished.
    BanishedIgnition,
    /// Enemy only, once per turn: while this card is in its owner's banished cards, its effect can be activated in
    /// answer to an attack, a monster effect or a special summon, and in its main phase (usually `ReturnBanished`:
    /// it comes back, and its own summon effects happen as it arrives, the herald's Accord among them). It cannot be
    /// used on the turn the card was banished. It answers by itself, like the enemy's traps.
    BanishedQuick,
    /// Enemy only, once per turn: when this card goes from the deck (its pool) to the graveyard by a mill: `MillSelf`,
    /// `MillTopOfDeck`, the cost `Mill`. Not by a draw, a destruction, a discard or a material. It happens at once, in
    /// the enemy's queue, never in the middle of a battle.
    WhenMilled,
    /// Enemy only, a face-up monster or spell, once per turn per card name: when a card of the opponent's goes from its
    /// deck to its graveyard by a mill (the enemy's `MillTopOfDeck`, or the opponent's own cost `Mill`). Not by a draw, a
    /// destruction or a discard. It happens at once, in the enemy's queue, never in the middle of a battle.
    WhenOpponentMilled,
    /// Enemy only, a face-up monster or spell: its effect happens at the start of its owner's turn, once, after the
    /// counters of that turn. A face-down card or one that has left the field does nothing.
    AtTurnStart,
    /// Replacement effect: when this monster would be destroyed.
    WouldBeDestroyed,
    /// A set trap reacting when one of its owner's monsters is destroyed.
    WhenOwnMonsterDestroyed,
    /// A set trap reacting when the opponent special summons a monster.
    WhenOpponentSpecialSummons,
    /// A set trap reacting when one of its owner's monsters destroys a monster by battle.
    WhenOwnMonsterDestroysByBattle,
    /// A face-up card of yours, once per turn per card name: when you pay life (damage isn't paying; a cost lowered to 0
    /// pays nothing). It happens at once: nothing is asked and nothing answers it. Nothing for a piloted side.
    OnLifePaid,
    /// As `OnLifePaid`, when you recover life (a heal that gains nothing is none).
    OnLifeRegained,
    /// A monster of yours that enters your hand by a draw (a turn's draw, the opening hand, `Draw`; not a search or a
    /// return): its effect happens at once, nothing is asked. The enemy has none.
    WhenDrawn,
    /// A face-up monster of yours that an enemy monster attacks (any attack that picks it): its effect happens at the
    /// declaration, once while it is face up (it comes back with a new copy on the field), nothing is asked and nothing
    /// answers it. Walls use it with `DestroyAttacker`: the attacker is destroyed before the attack resolves. The enemy
    /// does not read it when it picks its target.
    WhenAttacked,
}

/// Which of the opponent's cards an effect can hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Zones {
    #[default]
    Any,
    Monster,
    SpellTrap,
    /// A face-down spell, trap or monster.
    FaceDown,
}

/// What makes a face-down monster emerge (`CardDef::burrow`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Emerge {
    /// It is attacked.
    Attacked,
    /// Another monster of its side is destroyed (one monster emerges for each).
    AllyDestroyed,
    /// A turn of its side starts.
    TurnStart,
}

/// A `max` that takes every matching card (Requiem shuffles them all back; Reprise, up to 3, picks).
pub const ALL: u8 = 99;

/// What adds a counter to a counter spell (`CounterBoost`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CounterSource {
    /// One of its owner's monsters tags out.
    #[default]
    TagOut,
    /// Its owner's turn starts.
    OwnTurnStart,
    /// Its owner summons a monster.
    OwnSummon,
    /// One of its owner's monsters emerges.
    Emerge,
    /// Its owner returns one of the opponent's cards to the hand.
    Returned,
    /// One of its owner's cards is banished.
    Banished,
    /// One of its owner's cards is milled, or a card is milled from the opponent's deck by its owner.
    Milled,
}
