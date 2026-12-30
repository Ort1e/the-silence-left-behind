//! What an effect does.

use super::trigger::{CounterSource, Zones};
use crate::card::Filter;
use duel_core_macros::Catalogue;
use serde::{Deserialize, Serialize};

fn one() -> u8 {
    1
}

/// What an effect does. The engine interprets these.
#[derive(Debug, Clone, Serialize, Deserialize, Catalogue)]
pub enum Action {
    /// Special summon 1 matching monster from your deck, chosen when the effect resolves. A piloted side's deck is its
    /// current pool, at random (also for the other deck words).
    SpecialSummonFromDeck(Filter),
    /// Special summon 1 matching monster from your graveyard (its target, chosen when the effect is activated).
    SpecialSummonFromGraveyard(Filter),
    /// Add 1 matching card from your deck to your hand, chosen when the effect resolves. A piloted side keeps it: its
    /// next summon, or spell and trap, plays it.
    SearchDeck(Filter),
    /// Send 1 matching card from your deck to the graveyard, chosen when the effect resolves.
    SendFromDeckToGraveyard(Filter),
    /// Shuffle banished matching cards into the deck (a Vestige goes to the Vestiges), then draw. With a
    /// `max` below all, you pick them one at a time and can stop (`Prompt::Recycle`).
    ShuffleBanishedIntoDeck {
        /// How many at most (`card::ALL`: every one, nothing asked).
        max: u8,
        filter: Filter,
        /// Cards drawn after.
        draw: u8,
        /// The draw happens only if at least this many cards were shuffled (0: always).
        #[serde(default)]
        draw_min: u8,
    },
    /// Trap: negate an attack.
    NegateAttack,
    /// This monster's ATK becomes this value (Ringborn's tag-in: Toothbearer).
    SetAtk(i32),
    /// This monster's DEF becomes this value (Ringborn's tag-in: Sandwarden).
    SetDef(i32),
    /// Continuous: monsters you control that match gain ATK (on a monster: the others).
    BoostAtk { filter: Filter, amount: i32 },
    /// Continuous, on a spell: every matching monster on the field gains ATK, whoever controls it (Unfinished Spire:
    /// every Machine, the enemy's too).
    BoostAllAtk { filter: Filter, amount: i32 },
    /// Continuous: monsters you control that match gain DEF (on a monster: the others).
    BoostDef { filter: Filter, amount: i32 },
    /// Equip: the equipped monster gains ATK.
    EquipAtk(i32),
    /// Continuous: each `on` event adds a counter (up to `max_counters`); matching monsters gain
    /// ATK per counter.
    CounterBoost {
        filter: Filter,
        per_counter: i32,
        #[serde(default)]
        max_counters: Option<u8>,
        #[serde(default)]
        on: CounterSource,
    },
    /// The next enemy turn picks its monster from the next pool.
    NextPoolEarly,
    /// Enemy trap: when its monster is attacked, no damage, no destruction, then it tags out.
    EvadeAndTagOut,
    /// While on the field: deal damage when this monster destroys a monster by battle.
    BurnOnBattleDestroy(i32),
    /// Draw this many cards (an empty deck adds fatigue, as a turn's draw does). A piloted side plays one more spell or trap.
    Draw(u8),
    /// Trap: negate the monster effect being activated.
    NegateEffect,
    /// Continuous, once per turn: during the enemy's turn you can use the graveyard effect
    /// of a card matching the filter (in a response window). Nothing for a piloted side.
    QuickGraveyardEffects(Filter),
    /// Add 1 matching banished card to your hand.
    AddBanishedToHand(Filter),
    /// Add 1 matching banished card to your hand, picked when it resolves: a second one after `AddBanishedToHand`.
    /// A player's power.
    PickBanishedToHand(Filter),
    /// Set 1 matching spell or trap from your deck.
    SetFromDeck(Filter),
    /// Set 1 matching spell or trap from your deck or your graveyard, chosen when the effect resolves: the
    /// graveyard's copy first. A player's power: nothing for a piloted side.
    SetFromDeckOrGraveyard(Filter),
    /// Destroy `count` of the opponent's cards in `zones` (the player picks 1, the enemy aims).
    DestroyCards {
        #[serde(default)]
        zones: Zones,
        #[serde(default = "one")]
        count: u8,
    },
    /// Destroy every one of the opponent's cards in `zones`: nothing is picked.
    DestroyAll {
        #[serde(default)]
        zones: Zones,
    },
    /// Banish 1 of the opponent's cards in `zones`.
    BanishCards {
        #[serde(default)]
        zones: Zones,
    },
    /// Effigy: attach 1 matching banished card to this monster as material.
    AttachBanished(Filter),
    /// One of these, picked by the target: e.g. banish an enemy card or attach a banished card.
    OneOf(Vec<Action>),
    /// One of these, picked by the opponent (a person is asked, `Prompt::Choice`); the caster resolves it.
    /// E.g. Scorch: the player takes the burn or lets a monster come back.
    OpponentChooses(Vec<Action>),
    /// Replacement (`WouldBeDestroyed`): detach 1 material instead of being destroyed.
    DetachInstead,
    /// Replacement (`WouldBeDestroyed`): its equip spell giving the least ATK goes to the graveyard instead of it.
    UnequipInstead,
    /// Power: Cortege summon using monsters in your graveyard as material (they are banished).
    CortegeSummonFromGraveyard,
    /// Power: `CortegeSummonFromGraveyard` needing one material fewer, never less than 1.
    CortegeSummonFewer,
    /// Power: `CortegeSummonFromGraveyard` where your banished cards can be materials too (they stay banished).
    CortegeSummonBanished,
    /// The monster this effect targeted, once on your field, gains ATK until the end of this turn: a second action
    /// after a summon.
    TargetTurnAtk(i32),
    /// Banish 1 card from the opponent's graveyard (the last monster, else the last card).
    BanishFromOpponentGraveyard,
    /// Banish the top cards of the opponent's deck (this many), face up. A side with no deck (an enemy) loses that
    /// many random monsters of its current pool to its banished cards instead. A card it cannot take adds the
    /// opponent a fatigue counter, as a draw from an empty deck does, and a side with no deck also takes one for each
    /// banish past its clock (`pool_clock_percent` in `data/rules.ron`: cards taken against the turn). Each card taken
    /// counts for its owner's `CounterSource::Banished` and for yours: the Collector's collection.
    BanishTopOfDeck(u8),
    /// Send the top cards of the opponent's deck (this many) to its graveyard, face up: milled, so their
    /// `WhenMilled` effects happen. A side with no deck (an enemy) sends that many random monsters of its current pool
    /// to its graveyard instead. A card it cannot take, and each one past its clock (`pool_clock_percent`), is a
    /// fatigue counter, as for `BanishTopOfDeck`. Each card taken counts for `CounterSource::Milled` of its taker:
    /// the Prompters' book.
    MillTopOfDeck(u8),
    /// Enemy only: send this many random monsters of your current pool to your graveyard (a mill of your own deck, as
    /// the cost `Mill` paid for free). Each one is milled: its `WhenMilled` effect happens.
    MillSelf(u8),
    /// Enemy only: amalgam summon an Amalgam monster of your vestiges whose materials are monsters of your
    /// graveyard, banished as the summon's cost (the field is not touched).
    AmalgamFromGraveyard,
    /// Deal this much damage to the opponent.
    Burn(i32),
    /// Deal this much damage if the opponent controls no monsters.
    BurnIfOpponentNoMonsters(i32),
    /// Trap: deal half the ATK of the monster just destroyed by battle.
    BurnHalfDestroyedAtk,
    /// Equip: the equipped monster deals piercing damage to defense monsters.
    Piercing,
    /// Matching monsters you control gain ATK until the end of this turn.
    TurnBoostAtk { filter: Filter, amount: i32 },
    /// Continuous: this monster can attack twice per turn.
    ExtraAttack,
    /// Continuous, on a spell: while face up, whoever controls it, each side attacks with only one monster a turn.
    /// That monster keeps its second attack; destroying it or negating its attack gives no other.
    OneAttacker,
    /// Trap: the summoned monster can't attack this turn.
    CannotAttackThisTurn,
    /// Trap (`WhenOpponentSpecialSummons`): the summoned monster can't attack this turn nor in
    /// its owner's next turn.
    HoldSummoned,
    /// Trap (`WhenEnemyMonsterEffect`, with `NegateEffect`): the monster whose effect is negated is destroyed.
    DestroyNegated,
    /// Continuous (once per turn): negate the activation of an opponent's spell or trap.
    NegateSpellTrap,
    /// Continuous (once per turn): negate the first attack declared against its controller.
    BlockAttack,
    /// Enemy only: if you control another monster matching the filter, special summon 1 matching
    /// main-deck monster from your current pool.
    SummonFromPool(Filter),
    /// Enemy only: amalgam summon an Amalgam monster of your vestiges. One material was on your
    /// field before this turn, the others come from your field or, failing that, your current pool.
    AmalgamSummon,
    /// Halve the ATK of the opponent's highest-ATK monster.
    HalveOpponentAtk,
    /// Trap (`WhenEnemyAttacks`): halve the attacking monster's ATK, before the battle.
    HalveAttackerAtk,
    /// Quick: the attacking monster returns to its owner's hand if its level is this or less, else its ATK is
    /// halved before the battle.
    ReturnAttackerOrHalve(u8),
    /// Continuous: at the start of each of its controller's turns, deal this much damage.
    BurnEachTurn(i32),
    /// Continuous: each attack declared against its controller costs the attacker's controller this much life.
    AttackToll(i32),
    /// Trap: negate the attack and deal the attacker's ATK to its controller.
    ReflectAttack,
    /// Enemy only: this many of your face-down monsters emerge.
    Unearth(u8),
    /// Continuous: ATK for each other matching monster you control, to this monster, or (field spell) to each match.
    BoostPerAlly { filter: Filter, amount: i32 },
    /// Continuous, once per turn: another matching monster you control isn't destroyed.
    ProtectAllies(Filter),
    /// Recover life points.
    GainLife(i32),
    /// Return 1 of the opponent's cards in `zones` to its hand (a Vestige to the Vestiges).
    ReturnToHand {
        #[serde(default)]
        zones: Zones,
    },
    /// The opponent's highest-ATK monster can't attack in its owner's next turn.
    CannotAttackNextTurn,
    /// `OnBanished`: special summon this card from its owner's banished cards, if there is room.
    ReturnBanished,
    /// Accord summon: if the field holds the materials (all matching, exactly one herald, the levels adding up to
    /// the Accord monster's level), summon it, the materials going to the graveyard. Enemy vestiges; the Accord
    /// step of its turn does the same without a card.
    Accord,
    /// Banish 1 matching monster from your deck, picked when it resolves. The enemy, which has no deck, banishes one
    /// of its current pool (or beyond it), and only one that acts when banished.
    BanishFromDeck(Filter),
    /// Banish 1 matching card from your own graveyard, picked when it resolves (a person is asked; the enemy takes the
    /// first). A banished card that acts when banished (`OnBanished`) does so. The effect can't be used with no match.
    BanishFromOwnGraveyard(Filter),
    /// Continuous: your matching monsters that are destroyed are banished, not sent to the graveyard.
    BanishDestroyed(Filter),
    /// Continuous: the opponent's matching monsters that are destroyed are banished, not sent to the graveyard.
    BanishOpponentDestroyed(Filter),
    /// Continuous: a monster of yours that returns from the banished cards (`ReturnBanished`) gains this much ATK
    /// until the end of the turn.
    BoostOnReturn(i32),
    /// This monster gains ATK: while it is face up (`Continuous`), else until the end of the turn.
    SelfAtk(i32),
    /// `OnLifePaid` or `OnLifeRegained`, on a spell: this card gains 1 counter, up to `max`.
    AddCounter { max: u8 },
    /// `OnLifePaid` or `OnLifeRegained`, on a spell: removes its counters and deals this much damage for each.
    BurnCounters(i32),
    /// Trap (`WhenEnemyAttacks`, with `NegateAttack`): the attacking monster is destroyed.
    DestroyAttacker,
    /// `WhenDrawn`: this card is special summoned from your hand (your normal summon isn't used). With no free monster
    /// zone it stays in your hand.
    SpecialSummonSelf,
    /// `WhenDrawn`: you must normal summon this card at your next chance (the legal moves are only its summons, with the
    /// tributes it needs). Waits while your normal summon is used; dropped if no monster zone is free when your main
    /// phase starts or when it is drawn. One normal summon a turn: two such cards are summoned in two turns.
    MustNormalSummon,
    /// Turn 1 face-up monster of either side face-down in defense position (never a Cortege, which has none). It loses all that
    /// affects it: ATK and DEF changes, holds, its equips, `NegateMonster`. It isn't a negation: what it activated still
    /// resolves, and removal aimed at it still hits it. It turns up again by its position change. The player's only.
    FlipFaceDown,
    /// Trap (`WhenEnemyMonsterEffect`): that monster's effects are negated while it stays face-up on the field, the one it
    /// activated included if it is still negated when that effect resolves.
    NegateMonster,
    /// Destroy this monster (it goes to the graveyard; a `WouldBeDestroyed` effect can replace it).
    DestroySelf,
}

impl Action {
    /// True if the action only acts where the engine reads it (continuous, replacement and trap actions, through
    /// `Game::active_effects` and the card's own effects): resolving it does nothing.
    #[expect(
        clippy::too_many_lines,
        reason = "one exhaustive match: every word on one side"
    )]
    pub(crate) fn is_passive(&self) -> bool {
        // No wildcard: a new variant must be put on one side, and `resolve_action` must then handle it or not.
        match self {
            Action::NegateAttack
            | Action::BoostAtk { .. }
            | Action::BoostAllAtk { .. }
            | Action::BoostDef { .. }
            | Action::BoostPerAlly { .. }
            | Action::ProtectAllies(..)
            | Action::EquipAtk(..)
            | Action::CounterBoost { .. }
            | Action::EvadeAndTagOut
            | Action::NegateEffect
            | Action::QuickGraveyardEffects(..)
            | Action::DetachInstead
            | Action::UnequipInstead
            | Action::BanishDestroyed(..)
            | Action::BanishOpponentDestroyed(..)
            | Action::BoostOnReturn(..)
            | Action::SelfAtk(..)
            | Action::AddCounter { .. }
            | Action::BurnCounters(..)
            | Action::DestroyAttacker
            | Action::Piercing
            | Action::ExtraAttack
            | Action::OneAttacker
            | Action::CannotAttackThisTurn
            | Action::HoldSummoned
            | Action::DestroyNegated
            | Action::NegateSpellTrap
            | Action::NegateMonster
            | Action::BlockAttack
            | Action::BurnEachTurn(..)
            | Action::AttackToll(..)
            | Action::ReflectAttack => true,
            Action::AddBanishedToHand(..)
            | Action::AmalgamSummon
            | Action::AmalgamFromGraveyard
            | Action::AttachBanished(..)
            | Action::BanishCards { .. }
            | Action::BanishFromDeck(..)
            | Action::BanishFromOpponentGraveyard
            | Action::BanishFromOwnGraveyard(..)
            | Action::BanishTopOfDeck(..)
            | Action::Burn(..)
            | Action::BurnHalfDestroyedAtk
            | Action::BurnIfOpponentNoMonsters(..)
            | Action::BurnOnBattleDestroy(..)
            | Action::CannotAttackNextTurn
            | Action::CortegeSummonFromGraveyard
            | Action::CortegeSummonFewer
            | Action::CortegeSummonBanished
            | Action::TargetTurnAtk(..)
            | Action::PickBanishedToHand(..)
            | Action::DestroyAll { .. }
            | Action::DestroyCards { .. }
            | Action::DestroySelf
            | Action::Draw(..)
            | Action::FlipFaceDown
            | Action::GainLife(..)
            | Action::HalveAttackerAtk
            | Action::HalveOpponentAtk
            | Action::MillSelf(..)
            | Action::MillTopOfDeck(..)
            | Action::SpecialSummonSelf
            | Action::MustNormalSummon
            | Action::NextPoolEarly
            | Action::OneOf(..)
            | Action::OpponentChooses(..)
            | Action::Accord
            | Action::ReturnAttackerOrHalve(..)
            | Action::ReturnBanished
            | Action::ReturnToHand { .. }
            | Action::SearchDeck(..)
            | Action::SendFromDeckToGraveyard(..)
            | Action::SetAtk(..)
            | Action::SetDef(..)
            | Action::SetFromDeck(..)
            | Action::SetFromDeckOrGraveyard(..)
            | Action::ShuffleBanishedIntoDeck { .. }
            | Action::SpecialSummonFromDeck(..)
            | Action::SpecialSummonFromGraveyard(..)
            | Action::SummonFromPool(..)
            | Action::TurnBoostAtk { .. }
            | Action::Unearth(..) => false,
        }
    }

    /// Every filter this action uses (for validation).
    pub fn filters(&self) -> Vec<&Filter> {
        match self {
            Action::SpecialSummonFromDeck(f)
            | Action::SpecialSummonFromGraveyard(f)
            | Action::SearchDeck(f)
            | Action::SendFromDeckToGraveyard(f) => vec![f],
            Action::ShuffleBanishedIntoDeck { filter, .. } => vec![filter],
            Action::QuickGraveyardEffects(f)
            | Action::AddBanishedToHand(f)
            | Action::SetFromDeck(f)
            | Action::SetFromDeckOrGraveyard(f)
            | Action::AttachBanished(f)
            | Action::ProtectAllies(f)
            | Action::SummonFromPool(f)
            | Action::BanishFromDeck(f)
            | Action::BanishFromOwnGraveyard(f)
            | Action::BanishDestroyed(f)
            | Action::BanishOpponentDestroyed(f) => vec![f],
            Action::TurnBoostAtk { filter, .. } => vec![filter],
            Action::OneOf(list) | Action::OpponentChooses(list) => {
                list.iter().flat_map(Action::filters).collect()
            }
            Action::BoostAtk { filter, .. }
            | Action::BoostDef { filter, .. }
            | Action::BoostAllAtk { filter, .. }
            | Action::BoostPerAlly { filter, .. }
            | Action::CounterBoost { filter, .. } => vec![filter],
            _ => vec![],
        }
    }
}
