use crate::content::tests::{collect, repository};
use crate::{Content, Lang};

/// The repository's data, the French of its content replaced by these files.
fn with_french(french: &[(&str, &str)]) -> Result<Content, String> {
    let mut files = Vec::new();
    collect(&repository(), "", &mut files);
    let kept = [
        "lang/fr/text.ron",
        "lang/fr/nouns.ron",
        "lang/fr/describe.ron",
    ];
    files.retain(|(p, _)| !p.starts_with("lang/fr/") || kept.contains(&p.as_str()));
    let list = files.iter().map(|(p, t)| (p.as_str(), t.as_str()));
    Content::from_list(&list.chain(french.iter().copied()).collect::<Vec<_>>())
}

#[test]
fn a_translated_name_is_read_in_its_language_only() {
    let cards = r#"{ "sexton": (name: "Fossoyeur") }"#;
    let class = r#"(name: "Airain", powers: { "overture": "Ouverture" })"#;
    let event = r#"{ "forgotten_offering": (choices: ["Laisser", "Prendre"]) }"#;
    let c = with_french(&[
        ("lang/fr/archetypes/dirgewrought/cards.ron", cards),
        ("lang/fr/archetypes/dirgewrought/archetype.ron", class),
        ("lang/fr/enemies/ringborn/enemy.ron", r#"(name: "Annelés")"#),
        ("lang/fr/events.ron", event),
    ])
    .expect("loads");
    let sexton = c.cards.id("sexton");
    let a = c.archetype("dirgewrought").expect("a class");
    let overture = a.powers.iter().find(|p| p.id == "overture").expect("it");
    let ringborn = c.enemy("ringborn").expect("an enemy");
    let e = c.event("forgotten_offering").expect("an event");
    let named = |l| {
        [
            c.card_name(l, sexton),
            c.archetype_name(l, a),
            c.power_name(l, overture),
            c.enemy_name(l, ringborn),
            c.choice_label(l, e, 1),
        ]
    };
    let french = ["Fossoyeur", "Airain", "Ouverture", "Annelés", "Prendre"];
    assert_eq!(named(Lang::Fr), french);
    assert!(named(Lang::En).iter().zip(french).all(|(a, b)| *a != b));
    // The rest reads in English.
    let rest = |l| {
        [
            c.card_flavor(l, sexton),
            Some(c.event_text(l, e)),
            c.archetype_intro(l, a),
        ]
    };
    assert_eq!(rest(Lang::Fr), rest(Lang::En));
    assert!(
        rest(Lang::En)
            .iter()
            .all(|t| t.is_some_and(|t| t.len() > 10))
    );
}

#[test]
fn what_is_missing_is_counted() {
    let file = "enemies/ringborn/enemy.ron";
    let none = with_french(&[]).expect("loads");
    let some = with_french(&[("lang/fr/enemies/ringborn/enemy.ron", r#"(name: "A")"#)]);
    let some = some.expect("loads");
    assert_eq!(none.untranslated(Lang::Fr).get(file), Some(&1));
    assert_eq!(some.untranslated(Lang::Fr).get(file), None);
    assert!(none.untranslated(Lang::En).is_empty());
}

#[test]
fn an_unknown_id_is_an_error() {
    let wrong = [
        (
            "lang/fr/archetypes/dirgewrought/cards.ron",
            r#"{ "nobody": () }"#,
        ),
        // A card of another folder.
        ("lang/fr/enemies/ringborn/cards.ron", r#"{ "sexton": () }"#),
        ("lang/fr/enemies/nobody/cards.ron", "{}"),
        (
            "lang/fr/archetypes/dirgewrought/archetype.ron",
            r#"(powers: { "nobody": "" })"#,
        ),
        ("lang/fr/generic.ron", r#"(relics: { "nobody": "" })"#),
        ("lang/fr/events.ron", r#"{ "nobody": () }"#),
        (
            "lang/fr/events.ron",
            r#"{ "forgotten_offering": (choices: [""]) }"#,
        ),
        ("lang/fr/enemies/ringborn/enemy.ron", r#"(nom: "")"#),
    ];
    for (path, text) in wrong {
        assert!(with_french(&[(path, text)]).is_err(), "{path}: {text}");
    }
}

/// The repository's data, with `from` replaced by `to` in one file.
pub(crate) fn edited(path: &str, from: &str, to: &str) -> Result<Content, String> {
    let mut files = Vec::new();
    collect(&repository(), "", &mut files);
    let file = files.iter_mut().find(|(p, _)| p == path);
    let (_, text) = file.unwrap_or_else(|| panic!("{path}"));
    assert!(text.contains(from), "{path}: {from}");
    *text = text.replacen(from, to, 1);
    let list = files.iter().map(|(p, t)| (p.as_str(), t.as_str()));
    Content::from_list(&list.collect::<Vec<_>>())
}

#[test]
fn english_has_everything() {
    let cards = "lang/en/archetypes/dirgewrought/cards.ron";
    let class = "lang/en/archetypes/dirgewrought/archetype.ron";
    let (generic, events) = ("lang/en/generic.ron", "lang/en/events.ron");
    let ringborn = "lang/en/enemies/ringborn/enemy.ron";
    let draft = "\"silent_score\": \"The first time";
    let wrong = [
        (
            cards,
            "\"Dirgewrought Sexton\"",
            "\"\"",
            "'sexton' has no name",
        ),
        (cards, "\"sexton\"", "\"nobody\"", "'nobody' isn't in"),
        (
            class,
            "\"Dirgewrought\"",
            "\"\"",
            "'dirgewrought' has no name",
        ),
        (class, "\"Overture\"", "\"\"", "'overture' has no name"),
        (
            class,
            "\"Tuning Fork\"",
            "\"\"",
            "'tuning_fork' has no name",
        ),
        // A draft has a name and a text.
        (
            class,
            "\"Silent Score\"",
            "\"\"",
            "'silent_score' has no name",
        ),
        (class, draft, "// ", "'silent_score' has no text"),
        (
            class,
            draft,
            "\"tuning_fork\": \"",
            "'tuning_fork' isn't a draft relic",
        ),
        (
            generic,
            "\"Quiet Bell\"",
            "\"\"",
            "'quiet_bell' has no name",
        ),
        (
            generic,
            "\"Mirror Water\"",
            "\"\"",
            "'mirror_water' has no name",
        ),
        (ringborn, "\"Ringborn\"", "\"\"", "'ringborn' has no name"),
        (
            events,
            "\"The Hollow Well\"",
            "\"\"",
            "'hollow_well' has no name",
        ),
        (events, "text: \"A well", "// ", "'hollow_well' has no text"),
        (
            events,
            "\"Turn away\"",
            "\"\"",
            "'old_passage' has no label",
        ),
        (events, ", \"Turn away\"", "", "'old_passage' has 1 choices"),
        (events, "\"hollow_well\"", "\"hollow\"", "'hollow' isn't in"),
    ];
    for (path, from, to, why) in wrong {
        let e = edited(path, from, to).expect_err(from);
        assert!(e.contains(path) && e.contains(why), "{from}: {e}");
    }
}

/// The texts of a language are nowhere else.
#[test]
fn a_text_in_a_definition_is_an_error() {
    let cards = "archetypes/dirgewrought/cards.ron";
    let class = "archetypes/dirgewrought/archetype.ron";
    let wrong = [
        (
            cards,
            "id: \"sexton\",",
            &["name", "flavor", "text", "hint"][..],
        ),
        (class, "starter: (", &["name", "intro"]),
        (class, "id: \"overture\",", &["name"]),
        (class, "id: \"silent_score\",", &["name", "text"]),
        ("enemies/ringborn/enemy.ron", "life_points: ", &["name"]),
        ("events.ron", "id: \"hollow_well\",", &["name", "text"]),
        ("events.ron", "outcomes: ", &["label"]),
        ("generic.ron", "staples: [", &["name"]),
        ("generic.ron", "id: \"cold_embers\",", &["name", "flavor"]),
    ];
    for (path, before, fields) in wrong {
        for field in fields {
            let to = format!("{field}: \"A text\", {before}");
            let e = edited(path, before, &to).expect_err(field);
            let named = e.contains(path) && e.contains(&format!("`{field}`"));
            assert!(named, "{path}, {field}: {e}");
        }
    }
}

#[test]
fn a_biome_has_a_name_in_each_language_and_an_optional_line() {
    let c = Content::load_default().expect("data/ loads");
    let b = c.biome(0).expect("a first biome");
    assert_eq!(c.biome_name(Lang::En, b), "Deep Forest");
    assert_eq!(c.biome_name(Lang::Fr, b), "Forêt profonde");
    assert_eq!(
        c.biome_intro(Lang::En, b),
        None,
        "the first biome shows the Doctrine's line"
    );
    let french = with_french(&[(
        "lang/fr/biomes.ron",
        r#"{ "nowhere": (name: "Nulle part") }"#,
    )]);
    assert!(
        french
            .unwrap_err()
            .contains("'nowhere' isn't in biomes.ron")
    );
}
