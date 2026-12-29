//! Relics, keywords, the events' outcomes and what they gave.

use super::*;
use crate::card::Action;
use crate::content::{Branch, EventChoice, EventOutcome, Odds, RelicEffect};
use crate::describe::relic::relic_text;
use crate::describe::*;
use crate::run::{Gain, Run};

fn relics() -> Vec<RelicEffect> {
    use RelicEffect::*;
    let amount = 300;
    let filter = || tag(PLURAL_TAG);
    let start = |count, filter| StartInGraveyard { count, filter };
    every!(RelicEffect:
        StartInGraveyard { .. } => [start(1, filter()), start(2, filter()), start(1, any())],
        EnergyOnCortegeSummon { .. } => [EnergyOnCortegeSummon { amount: 1 }],
        RaiseMillCost { .. } => [RaiseMillCost { amount: 1 }],
        HealAtStart { .. } => [HealAtStart { amount }],
        ReduceFirstBattleDamage { .. } => [ReduceFirstBattleDamage { amount }],
        BoostFirstSummon { .. } => [BoostFirstSummon { amount }],
        DrawOnFirstTurn { .. } => [DrawOnFirstTurn { count: 1 }, DrawOnFirstTurn { count: 2 }],
        HealOnFirstLoss { .. } => [HealOnFirstLoss { amount }],
        WeakenEnemies { .. } => [WeakenEnemies { amount }],
        LowerLifeCost { .. } => [LowerLifeCost { amount: 100 }],
        HealAfterWin { .. } => [HealAfterWin { amount }],
        DrawOnFirstGraveyardBanish { .. } => [DrawOnFirstGraveyardBanish { count: 1 }],
        StartBanished { .. } => [
            StartBanished { count: 1, filter: filter() },
            StartBanished { count: 2, filter: filter() },
        ],
        FewerTributes { .. } => [FewerTributes { count: 1 }, FewerTributes { count: 2 }],
        StartSet { .. } => [StartSet { count: 1, filter: any() }, StartSet { count: 2, filter: filter() }],
        SendOnFirstLoss { .. } => [SendOnFirstLoss { count: 1, filter: filter() }],
        AtkBoost { .. } => [
            AtkBoost { amount, filter: filter(), life_at_most: None },
            AtkBoost { amount, filter: any(), life_at_most: Some(4000) },
        ],
        BurnOnGraveyardBanish { .. } => [BurnOnGraveyardBanish { amount }],
        HealOnLifePaid { .. } => [HealOnLifePaid { amount }],
        BurnOnLifePaid { .. } => [BurnOnLifePaid { amount }],
        DrawOnFirstLifePaid { .. } => [DrawOnFirstLifePaid { count: 1 }],
        EnemyLessLife { .. } => [EnemyLessLife { percent: 10 }],
        CopyAddedCards => [CopyAddedCards],
        MoreShards { .. } => [MoreShards { percent: 50 }],
        MoreOffered { .. } => [MoreOffered { count: 1 }, MoreOffered { count: 2 }],
        MorePicks { .. } => [MorePicks { count: 1 }],
        ReminderDiscount { .. } => [ReminderDiscount { percent: 50 }],
        LifeCarried { .. } => [LifeCarried { percent: 10 }],
        WeakenFirstSummon { .. } => [WeakenFirstSummon { amount }],
        FullEnergyUnder { .. } => [FullEnergyUnder { life: 3000 }],
        DrawOnFirstLoss { .. } => [DrawOnFirstLoss { count: 1 }, DrawOnFirstLoss { count: 2 }],
        BurnOnFirstBanish { .. } => [BurnOnFirstBanish { amount }],
        HalveFirstBattleDamage => [HalveFirstBattleDamage],
        BoostOnFirstGraveyardLeave { .. } => [BoostOnFirstGraveyardLeave { amount }],
        HealUnder { .. } => [HealUnder { life: 4000, amount }],
        NegateFirstSpell => [NegateFirstSpell],
        SendOnFirstPower { .. } => [SendOnFirstPower { count: 1, filter: filter() }],
        EnergyOnPower { .. } => [EnergyOnPower { amount: 1 }],
        HealOnBanishedReturn { .. } => [HealOnBanishedReturn { amount, filter: filter() }],
        RecoverOnFirstPower { .. } => [RecoverOnFirstPower { count: 1, filter: filter() }],
    )
}

fn keywords() -> Vec<Keyword> {
    use Keyword::*;
    every!(Keyword:
        Erode => [Erode],
        TagOut => [TagOut],
        Emerge => [Emerge],
        Quick => [Quick],
        EnemyQuick => [EnemyQuick],
        Piercing => [Piercing],
        Herald => [Herald],
        Vestiges => [Vestiges],
        Pool => [Pool],
        Set => [Set],
        Tribute => [Tribute],
        SpecialSummon => [SpecialSummon],
        Banish => [Banish],
        Mill => [Mill],
        Negate => [Negate],
        Material => [Material],
        Counter => [Counter],
        DefensePosition => [DefensePosition],
        Cortege => [Cortege],
        Effigy => [Effigy],
        Accord => [Accord],
        Amalgam => [Amalgam],
    )
}

/// The outcomes, with the id of the card they name.
fn outcomes(card: &str) -> Vec<EventOutcome> {
    use EventOutcome::*;
    let unknown = "unknown".to_owned();
    every!(EventOutcome:
        Life(_) => [Life(500), Life(-600)],
        RemoveCard => [RemoveCard],
        Card(_) => [Card(card.to_owned()), Card(unknown)],
        PickStaple(_) => [PickStaple(3)],
        UnlockPower => [UnlockPower],
        GenericRelic => [GenericRelic],
        Relic(_) => [Relic("unknown".to_owned())],
        SwapCard => [SwapCard],
        PickRare(_) => [PickRare(3)],
        GainCurse(_) => [GainCurse(card.to_owned())],
        PayShards(_) => [PayShards(30)],
        CopyCard => [CopyCard],
        NextFight(_) => [NextFight(-20), NextFight(15)],
        Shards(..) => [Shards(5, 9)],
        Nothing => [Nothing],
    )
}

fn gains(card: usize, power: &str, relic: &str) -> Vec<Gain> {
    let unknown = || "unknown".to_owned();
    every!(Gain:
        Gain::Life(_) => [Gain::Life(0), Gain::Life(500), Gain::Life(-600)],
        Gain::Removed(_) => [Gain::Removed(card)],
        Gain::Swapped { .. } => [Gain::Swapped { from: card, to: card }],
        Gain::Card(_) => [Gain::Card(card)],
        Gain::CardReward => [Gain::CardReward],
        Gain::Power(_) => [Gain::Power(power.to_owned()), Gain::Power(unknown())],
        Gain::Relic(_) => [
            Gain::Relic(None),
            Gain::Relic(Some(relic.to_owned())),
            Gain::Relic(Some(unknown())),
        ],
        Gain::Shards(_) => [Gain::Shards(5)],
        Gain::ShardsPaid(_) => [Gain::ShardsPaid(30)],
        Gain::NextFight(_) => [Gain::NextFight(-20), Gain::NextFight(15)],
        Gain::Nothing => [Gain::Nothing],
    )
}

pub(super) fn add(book: &mut Book) {
    for r in relics() {
        let name = book.name("Relic", &r);
        book.add(&name, |l| relic_text(l, &r));
    }
    for k in keywords() {
        let name = book.name("Keyword", &k);
        book.add(&name, |l| keyword_text(l, k));
    }

    let mut c = book.content.clone();
    // What they do is not the data's.
    c.archetypes[0].powers[0].actions = vec![Action::Draw(2)];
    c.relics[0].effect = Some(RelicEffect::HealAtStart { amount: 300 });
    let sexton = c.cards.id("sexton");
    let (class, relic) = (&c.archetypes[0], &c.relics[0]);
    let power = &class.powers[0];
    let unnamed = |lang, text: String| {
        text.replace(c.card_name(lang, sexton), "{card}")
            .replace(c.power_name(lang, power), "{power}")
            .replace(c.relic_name(lang, relic), "{relic}")
    };
    let choice = |outcomes| EventChoice {
        outcomes,
        ..EventChoice::default()
    };
    for o in outcomes("sexton") {
        let name = book.name("Outcome", &o);
        let one = choice(vec![o]);
        book.add(&name, |l| unnamed(l.lang, choice_text(l, &c, &one)));
    }
    let two = choice(vec![EventOutcome::Life(-600), EventOutcome::RemoveCard]);
    book.add("Outcome.two", |l| choice_text(l, &c, &two));
    let none = choice(Vec::new());
    book.add("Outcome.none", |l| choice_text(l, &c, &none));
    let on = EventChoice {
        then: Some("deeper".to_owned()),
        ..EventChoice::default()
    };
    book.add("Outcome.GoesOn", |l| choice_text(l, &c, &on));
    let rolled = EventChoice {
        odds: Some(Odds {
            percent: 60,
            good: Branch {
                outcomes: vec![EventOutcome::GenericRelic],
                then: None,
            },
            bad: Branch::default(),
        }),
        ..EventChoice::default()
    };
    book.add("Outcome.Chance", |l| choice_text(l, &c, &rolled));

    let run = Run::new(&c, &class.id, 1).expect("a run");
    for gain in gains(sexton, &power.id, &relic.id) {
        let name = book.name("Gain", &gain);
        book.add(&name, |l| {
            unnamed(l.lang, gain_text(l, &c, &run.archetype, &gain))
        });
    }
}
