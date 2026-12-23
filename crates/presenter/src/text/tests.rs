use super::*;
use crate::session::Speed;
use duel_core::Who;
use duel_core::lang::Texts;
use duel_core::test_support::test_content;

fn table(ron: &str) -> Texts {
    ron::from_str(ron).expect("a table")
}

#[test]
fn every_sentence_is_written_in_every_language() {
    check(test_content()).expect("data/ matches the keys");
}

#[test]
fn a_missing_key_an_unknown_one_and_a_wrong_value_are_named() {
    let mut c = test_content().clone();
    let fr = table(r#"{ "Menu": { "Quit": "{x}", "Intr": "" } }"#);
    c.texts.insert(Lang::Fr, fr);
    let e = check(&c).expect_err("wrong");
    for part in [
        "lang/fr/text.ron: Menu.Intro is missing",
        "lang/fr/text.ron: Menu.Quit has the values",
        "lang/fr/text.ron: Menu.Intr is unknown",
    ] {
        assert!(e.contains(part), "{part} not in {e}");
    }
    assert!(!e.contains("lang/en/text.ron"), "{e}");
}

#[test]
fn a_short_name_has_no_archetype() {
    let c = test_content();
    let short = |lang, id| Voice { lang, content: c }.short_card(c.cards.id(id));
    assert_eq!(short(Lang::En, "sexton"), "Sexton");
    assert_eq!(short(Lang::En, "crown_of_ash"), "Crown of Ash");
    assert_eq!(short(Lang::En, "drowned_cantor"), "Drowned Cantor");
    assert_eq!(short(Lang::Fr, "sexton"), "Fossoyeur");
    assert_eq!(short(Lang::Fr, "crown_of_ash"), "Couronne de cendres");
    assert_eq!(short(Lang::Fr, "rb_toothbearer"), "Porte-croc");
}

#[test]
fn a_boss_title_card_reads_its_name_and_its_acts() {
    let c = test_content();
    let en = Voice {
        lang: Lang::En,
        content: c,
    };
    let fr = Voice {
        lang: Lang::Fr,
        ..en
    };
    assert_eq!(
        en.say(Hud::BossName {
            name: "The Boss".into()
        }),
        "The Boss"
    );
    assert_eq!(
        fr.say(Hud::BossName {
            name: "Le Boss".into()
        }),
        "Le Boss"
    );
    assert_eq!(
        en.say(Hud::BossEntrance {
            name: "The Boss".into(),
            acts: 3
        }),
        "The Boss\nA play in 3 acts"
    );
}

#[test]
fn the_values_take_their_places() {
    let c = test_content();
    let en = Voice {
        lang: Lang::En,
        content: c,
    };
    let fr = Voice {
        lang: Lang::Fr,
        ..en
    };
    let held = || Ask::held("{k}".into(), Choice::Target, Some((2, 3)));
    // A value is not read again.
    assert_eq!(en.say(held()), "{k}: choose a target (2 of 3).");
    assert_eq!(fr.say(held()), "{k} : choisissez une cible (2 sur 3).");
    assert_eq!(en.say(Stop::take_cards(1)), "Take 1 card");
    assert_eq!(fr.say(Stop::take_cards(4)), "Prendre 4 cartes");
    assert_eq!(fr.say(Hud::enemy_speed(Speed::Slow)), "Ennemi : lent");
    let damage = |who| Told::Damage {
        who,
        amount: 500,
        left: 10,
    };
    assert_eq!(
        en.say(damage(Who::Enemy)),
        "Enemy takes 500 damage (10 LP left)."
    );
    assert_eq!(
        fr.say(damage(Who::Player)),
        "Vous subissez 500 dégâts (10 PV restants)."
    );
    let attack = Told::Attacks {
        who: Who::Enemy,
        card: c.cards.id("sexton"),
        target: Some(Attacked::FaceDown),
    };
    let name = fr.card(c.cards.id("sexton"));
    assert_eq!(
        fr.say(attack),
        format!("Ennemi : {name} attaque un monstre face cachée.")
    );
}

#[test]
fn a_release_name_is_translated_and_falls_back_to_english() {
    use crate::changelog::{Line, Release};
    let c = test_content();
    let named = |version: &str, name: &str, title: &str| Release {
        version: version.to_owned(),
        name: Some(name.to_owned()),
        title: title.to_owned(),
        lines: Vec::<Line>::new(),
    };
    let fr = Voice {
        lang: Lang::Fr,
        content: c,
    };
    let en = Voice {
        lang: Lang::En,
        content: c,
    };
    // Written in French under its version.
    let curtain = named(
        "1.5.0",
        "The Curtain Rises",
        "1.5.0 · The Curtain Rises - 2027-01-01",
    );
    assert_eq!(
        fr.release_name(&curtain).as_deref(),
        Some("Le Rideau se lève")
    );
    assert_eq!(
        fr.release_title(&curtain),
        "1.5.0 · Le Rideau se lève - 2027-01-01"
    );
    assert_eq!(
        en.release_name(&curtain).as_deref(),
        Some("The Curtain Rises")
    );
    assert_eq!(en.release_title(&curtain), curtain.title);
    // Not written in French: the English name stays.
    let other = named("1.4.0", "Some Name", "1.4.0 · Some Name - 2026-12-08");
    assert_eq!(fr.release_name(&other).as_deref(), Some("Some Name"));
    assert_eq!(fr.release_title(&other), other.title);
    // No name at all.
    let plain = Release {
        version: "1.0.0".to_owned(),
        name: None,
        title: "1.0.0".to_owned(),
        lines: Vec::new(),
    };
    assert_eq!(fr.release_name(&plain), None);
    assert_eq!(fr.release_title(&plain), "1.0.0");
}
