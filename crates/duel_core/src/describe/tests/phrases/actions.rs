//! What effects do and cost.

use super::*;
use crate::card::{Action, Cost, CounterSource, Zones};
use crate::describe::*;

/// Both kinds of names, and none.
fn filters() -> [Filter; 3] {
    let monsters = Filter {
        monster: true,
        ..tag(PLURAL_TAG)
    };
    [any(), tag(TAG), monsters]
}

fn with(make: impl Fn(Filter) -> Action) -> Vec<Action> {
    filters().map(make).into_iter().collect()
}

fn zones() -> Vec<Zones> {
    every!(Zones:
        Zones::Any => [Zones::Any],
        Zones::Monster => [Zones::Monster],
        Zones::SpellTrap => [Zones::SpellTrap],
        Zones::FaceDown => [Zones::FaceDown],
    )
}

fn hits(count: u8) -> Vec<Action> {
    let hit = |zones| Action::DestroyCards { zones, count };
    zones().into_iter().map(hit).collect()
}

fn returns() -> Vec<Action> {
    let back = |zones| Action::ReturnToHand { zones };
    zones().into_iter().map(back).collect()
}

fn counters() -> Vec<Action> {
    let sources = every!(CounterSource:
        CounterSource::TagOut => [CounterSource::TagOut],
        CounterSource::OwnTurnStart => [CounterSource::OwnTurnStart],
        CounterSource::OwnSummon => [CounterSource::OwnSummon],
        CounterSource::Emerge => [CounterSource::Emerge],
        CounterSource::Returned => [CounterSource::Returned],
        CounterSource::Banished => [CounterSource::Banished],
        CounterSource::Milled => [CounterSource::Milled],
    );
    let mut out = Vec::new();
    for on in sources {
        for max_counters in [None, Some(4)] {
            out.push(Action::CounterBoost {
                filter: tag(PLURAL_TAG),
                per_counter: 200,
                max_counters,
                on,
            });
        }
    }
    out
}

fn shuffles() -> Vec<Action> {
    let mut out = Vec::new();
    for max in [3, 99] {
        for filter in [any(), tag(TAG), race()] {
            for draw in [0, 1, 2] {
                for draw_min in [0, 2] {
                    let filter = filter.clone();
                    out.push(Action::ShuffleBanishedIntoDeck {
                        max,
                        filter,
                        draw,
                        draw_min,
                    });
                }
            }
        }
    }
    out
}

fn wipes() -> Vec<Action> {
    let wipe = |zones| Action::DestroyAll { zones };
    zones().into_iter().map(wipe).collect()
}

fn banishes() -> Vec<Action> {
    let banish = |zones| Action::BanishCards { zones };
    zones().into_iter().map(banish).collect()
}

fn choice() -> Action {
    let banish = Action::BanishCards { zones: Zones::Any };
    Action::OneOf(vec![
        banish,
        Action::AttachBanished(race()),
        Action::Draw(2),
    ])
}

/// What a boost gives.
const AMOUNT: i32 = 300;

#[expect(clippy::too_many_lines, reason = "a sample per card-language word")]
fn actions() -> Vec<Action> {
    use Action::*;
    every!(Action:
        SpecialSummonFromDeck(_) => [with(SpecialSummonFromDeck)],
        SpecialSummonFromGraveyard(_) => [with(SpecialSummonFromGraveyard)],
        SearchDeck(_) => [with(SearchDeck)],
        SendFromDeckToGraveyard(_) => [with(SendFromDeckToGraveyard)],
        ShuffleBanishedIntoDeck { .. } => [shuffles()],
        NegateAttack => [vec![NegateAttack]],
        SetAtk(_) => [vec![SetAtk(2100)]],
        SetDef(_) => [vec![SetDef(2300)]],
        BoostAtk { .. } => [with(|filter| BoostAtk { filter, amount: AMOUNT })],
        BoostAllAtk { .. } => [with(|filter| BoostAllAtk { filter, amount: AMOUNT })],
        BoostDef { .. } => [with(|filter| BoostDef { filter, amount: AMOUNT })],
        EquipAtk(_) => [vec![EquipAtk(500)]],
        CounterBoost { .. } => [counters()],
        NextPoolEarly => [vec![NextPoolEarly]],
        EvadeAndTagOut => [vec![EvadeAndTagOut]],
        BurnOnBattleDestroy(_) => [vec![BurnOnBattleDestroy(500)]],
        Draw(_) => [vec![Draw(1), Draw(2)]],
        NegateEffect => [vec![NegateEffect]],
        QuickGraveyardEffects(_) => [with(QuickGraveyardEffects)],
        AddBanishedToHand(_) => [with(AddBanishedToHand)],
        PickBanishedToHand(_) => [with(PickBanishedToHand)],
        SetFromDeck(_) => [with(SetFromDeck)],
        SetFromDeckOrGraveyard(_) => [with(SetFromDeckOrGraveyard)],
        DestroyCards { .. } => [hits(0), hits(1), hits(2)],
        DestroyAll { .. } => [wipes()],
        BanishCards { .. } => [banishes()],
        AttachBanished(_) => [with(AttachBanished)],
        OneOf(_) => [vec![choice()]],
        OpponentChooses(_) => [vec![OpponentChooses(vec![Burn(800), SpecialSummonFromGraveyard(race())])]],
        DetachInstead => [vec![DetachInstead]],
        UnequipInstead => [vec![UnequipInstead]],
        CortegeSummonFromGraveyard => [vec![CortegeSummonFromGraveyard]],
        CortegeSummonFewer => [vec![CortegeSummonFewer]],
        CortegeSummonBanished => [vec![CortegeSummonBanished]],
        TargetTurnAtk(_) => [vec![TargetTurnAtk(500)]],
        BanishFromOpponentGraveyard => [vec![BanishFromOpponentGraveyard]],
        BanishTopOfDeck(_) => [vec![BanishTopOfDeck(2)]],
        MillTopOfDeck(_) => [vec![MillTopOfDeck(2)]],
        MillSelf(_) => [vec![MillSelf(2)]],
        AmalgamFromGraveyard => [vec![AmalgamFromGraveyard]],
        Burn(_) => [vec![Burn(500)]],
        BurnIfOpponentNoMonsters(_) => [vec![BurnIfOpponentNoMonsters(1000)]],
        BurnHalfDestroyedAtk => [vec![BurnHalfDestroyedAtk]],
        Piercing => [vec![Piercing]],
        TurnBoostAtk { .. } => [with(|filter| TurnBoostAtk { filter, amount: AMOUNT })],
        ExtraAttack => [vec![ExtraAttack]],
        OneAttacker => [vec![OneAttacker]],
        CannotAttackThisTurn => [vec![CannotAttackThisTurn]],
        HoldSummoned => [vec![HoldSummoned]],
        DestroyNegated => [vec![DestroyNegated]],
        FlipFaceDown => [vec![FlipFaceDown]],
        NegateMonster => [vec![NegateMonster]],
        NegateSpellTrap => [vec![NegateSpellTrap]],
        BlockAttack => [vec![BlockAttack]],
        SummonFromPool(_) => [with(SummonFromPool)],
        AmalgamSummon => [vec![AmalgamSummon]],
        HalveOpponentAtk => [vec![HalveOpponentAtk]],
        HalveAttackerAtk => [vec![HalveAttackerAtk]],
        ReturnAttackerOrHalve(_) => [vec![ReturnAttackerOrHalve(4)]],
        BurnEachTurn(_) => [vec![BurnEachTurn(200)]],
        AttackToll(_) => [vec![AttackToll(300)]],
        ReflectAttack => [vec![ReflectAttack]],
        SpecialSummonSelf => [vec![SpecialSummonSelf]],
        MustNormalSummon => [vec![MustNormalSummon]],
        DestroySelf => [vec![DestroySelf]],
        Unearth(_) => [vec![Unearth(1), Unearth(2)]],
        BoostPerAlly { .. } => [with(|filter| BoostPerAlly { filter, amount: AMOUNT })],
        // A card's gender shows in French.
        ProtectAllies(_) => [with(ProtectAllies)],
        GainLife(_) => [vec![GainLife(500)]],
        ReturnToHand { .. } => [returns()],
        CannotAttackNextTurn => [vec![CannotAttackNextTurn]],
        ReturnBanished => [vec![ReturnBanished]],
        Accord => [vec![Accord]],
        BanishFromDeck(_) => [with(BanishFromDeck)],
        BanishFromOwnGraveyard(_) => [with(BanishFromOwnGraveyard)],
        BanishDestroyed(_) => [with(BanishDestroyed)],
        BanishOpponentDestroyed(_) => [with(BanishOpponentDestroyed)],
        BoostOnReturn(_) => [vec![BoostOnReturn(500)]],
        SelfAtk(_) => [vec![SelfAtk(500)]],
        AddCounter { .. } => [vec![AddCounter { max: 3 }]],
        BurnCounters(_) => [vec![BurnCounters(300)]],
        DestroyAttacker => [vec![DestroyAttacker]],
    ).concat()
}

fn costs() -> Vec<Cost> {
    let mut out = Vec::new();
    for count in [1, 2] {
        for filter in filters() {
            let f = || filter.clone();
            out.extend(every!(Cost:
                Cost::Banish { .. } => [Cost::Banish { count, filter: f() }],
                Cost::ShuffleBanished { .. } => [Cost::ShuffleBanished { count, filter: f() }],
                Cost::Discard { .. } => [Cost::Discard { count, filter: f() }],
                Cost::Tribute { .. } => [Cost::Tribute { count, filter: f() }],
                Cost::Mill { .. } => [Cost::Mill { count }],
                Cost::Detach { .. } => [Cost::Detach { count }],
                Cost::Life(_) => [Cost::Life(500)],
                Cost::BanishField { .. } => [Cost::BanishField { count, filter: f() }],
            ));
        }
    }
    out
}

pub(super) fn add(book: &mut Book) {
    for a in actions() {
        let name = book.name("Action", &a);
        book.add(&name, |l| action_text(l, &a));
        let can = effect("OnSummon", a.clone());
        book.add(&format!("{name}.can"), |l| effect_text(l, &can));
        let mut monster = card("Monster");
        monster.effects = vec![effect("Continuous", a.clone())];
        book.add(&format!("{name}.monster"), |l| {
            card_text(l, &monster, monster.enemy)
        });
    }
    for c in costs() {
        let name = book.name("Cost", &c);
        book.add(&name, |l| cost_text(l, &c));
        let mut e = effect("OnSummon", Action::Draw(1));
        e.cost = Some(c);
        book.add(&format!("{name}.can"), |l| effect_text(l, &e));
        e.mandatory = true;
        book.add(&format!("{name}.do"), |l| effect_text(l, &e));
    }
}
