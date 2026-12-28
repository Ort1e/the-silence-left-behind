//! The parts of a card's text around its effects: triggers, materials, kinds, hints.

use super::*;
use crate::card::{Action, Emerge, Kind, Materials, Trigger};
use crate::describe::*;

fn triggers() -> Vec<Trigger> {
    use Trigger::*;
    every!(Trigger:
        OnSummon => [OnSummon],
        TagIn => [TagIn],
        BanishFromGraveyard => [BanishFromGraveyard],
        OnActivate => [OnActivate],
        WhenEnemyAttacks => [WhenEnemyAttacks],
        WhenEnemyMonsterEffect => [WhenEnemyMonsterEffect],
        WhenEnemySpell => [WhenEnemySpell],
        Continuous => [Continuous],
        Ignition => [Ignition],
        Quick => [Quick],
        OnEmerge => [OnEmerge],
        OnAllySummoned => [OnAllySummoned],
        OnAllyDestroyed => [OnAllyDestroyed],
        OnBanished => [OnBanished],
        BanishedIgnition => [BanishedIgnition],
        BanishedQuick => [BanishedQuick],
        WhenMilled => [WhenMilled],
        WhenOpponentMilled => [WhenOpponentMilled],
        AtTurnStart => [AtTurnStart],
        WouldBeDestroyed => [WouldBeDestroyed],
        WhenOwnMonsterDestroyed => [WhenOwnMonsterDestroyed],
        WhenOpponentSpecialSummons => [WhenOpponentSpecialSummons],
        WhenOwnMonsterDestroysByBattle => [WhenOwnMonsterDestroysByBattle],
        OnLifePaid => [OnLifePaid],
        OnLifeRegained => [OnLifeRegained],
        WhenDrawn => [WhenDrawn],
        WhenAttacked => [WhenAttacked],
    )
}

fn emerges() -> Vec<Emerge> {
    every!(Emerge:
        Emerge::Attacked => [Emerge::Attacked],
        Emerge::AllyDestroyed => [Emerge::AllyDestroyed],
        Emerge::TurnStart => [Emerge::TurnStart],
    )
}

fn add_triggers(book: &mut Book) {
    for trigger in triggers() {
        let name = book.name("Trigger", &trigger);
        for (mandatory, how) in [(false, "can"), (true, "do")] {
            let mut e = effect("OnSummon", Action::Draw(1));
            (e.trigger, e.mandatory) = (trigger, mandatory);
            book.add(&format!("{name}.{how}"), |l| effect_text(l, &e));
        }
    }
    let alone = [
        ("evade", "WhenEnemyAttacks", Action::EvadeAndTagOut),
        ("battle", "OnSummon", Action::BurnOnBattleDestroy(500)),
    ];
    for (name, trigger, action) in alone {
        let e = effect(trigger, action);
        book.add(&format!("Trigger.{name}"), |l| effect_text(l, &e));
    }
    let limited = [
        ("draw", Action::Draw(1)),
        ("block", Action::BlockAttack),
        ("protect", Action::ProtectAllies(tag(PLURAL_TAG))),
    ];
    for (name, action) in limited {
        for (how, turn, fight) in [
            ("turn", true, false),
            ("fight", false, true),
            ("both", true, true),
        ] {
            let mut e = effect("Continuous", action.clone());
            (e.once_per_turn, e.once_per_fight) = (turn, fight);
            book.add(&format!("Once.{name}.{how}"), |l| effect_text(l, &e));
        }
    }
}

fn add_materials(book: &mut Book) {
    let corteges = Filter {
        cortege: true,
        ..tag(TAG)
    };
    let of = |count, filter| Materials {
        count,
        filter,
        same_level: false,
        with_one: None,
        or: None,
    };
    let mut same = of(2, race());
    same.same_level = true;
    let mut one = of(3, any());
    one.with_one = Some(corteges.clone());
    let mut or = same.clone();
    or.or = Some(Box::new(of(1, corteges)));
    let lists = [
        ("one", of(1, tag(TAG))),
        ("many", of(2, tag(PLURAL_TAG))),
        ("same_level", same),
        ("with_one", one),
        ("or", or),
    ];
    for (name, m) in lists {
        book.add(&format!("Materials.{name}"), |l| materials_text(l, &m));
    }
    for count in [1, 2, 3] {
        for (name, filter) in [("any", any()), ("tag", tag(PLURAL_TAG))] {
            let mut d = card("Accord");
            d.level = 8;
            d.materials = Some(of(count, filter));
            book.add(&format!("Accord.{name}.{count}"), |l| {
                card_text(l, &d, d.enemy)
            });
        }
    }
}

fn add_kinds(book: &mut Book) {
    let kinds = every!(Kind:
        Kind::Monster => [Kind::Monster],
        Kind::Spell => [Kind::Spell],
        Kind::QuickSpell => [Kind::QuickSpell],
        Kind::ContinuousSpell => [Kind::ContinuousSpell],
        Kind::FieldSpell => [Kind::FieldSpell],
        Kind::EquipSpell => [Kind::EquipSpell],
        Kind::Trap => [Kind::Trap],
        Kind::Cortege => [Kind::Cortege],
        Kind::Effigy => [Kind::Effigy],
        Kind::Accord => [Kind::Accord],
        Kind::Amalgam => [Kind::Amalgam],
    );
    for kind in kinds {
        let name = book.name("Kind", &kind);
        let mut d = card(&format!("{kind:?}"));
        d.cortege_rating = 2;
        book.add(&name, |l| kind_text(l, &d));
    }
    let mut herald = card("Monster");
    herald.herald = true;
    book.add("Kind.herald", |l| kind_text(l, &herald));
}

fn add_parts(book: &mut Book) {
    let empty = card("Monster");
    book.add("Card.no_effect", |l| card_text(l, &empty, empty.enemy));
    let mut d = card("Monster");
    d.no_effigy_material = true;
    book.add("Card.no_effigy_material", |l| card_text(l, &d, d.enemy));
    d.defense_position = true;
    book.add("Card.in_defense", |l| card_text(l, &d, d.enemy));
    for e in emerges() {
        let name = book.name("Burrow", &e);
        let mut d = card("Monster");
        d.burrow = Some(e);
        book.add(&name, |l| card_text(l, &d, d.enemy));
    }
}

fn add_hints(book: &mut Book) {
    let mut hints = every!(Hint:
        // `emerges`, below.
        Hint::Emerges(_) => [Hint::Emerges(Emerge::Attacked)],
        Hint::Attacks => [Hint::Attacks],
        Hint::Effects => [Hint::Effects],
        Hint::Destruction => [Hint::Destruction],
        Hint::Summons => [Hint::Summons],
    );
    hints.extend(emerges().into_iter().skip(1).map(Hint::Emerges));
    for h in hints {
        let name = book.name("Hint", &h);
        book.add(&name, |l| hint_text(l, &h));
    }
}

pub(super) fn add(book: &mut Book) {
    add_triggers(book);
    add_materials(book);
    add_kinds(book);
    add_parts(book);
    add_hints(book);
}
