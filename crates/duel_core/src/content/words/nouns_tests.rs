use crate::content::words::tests::edited;

/// The content with `from` replaced by `to` in a file doesn't load: the error says `why` of `nouns`.
fn refused(path: &str, from: &str, to: &str, nouns: &str, why: &str) {
    let e = edited(path, from, to).expect_err(from);
    let line = e.lines().find(|l| l.contains(nouns) && l.contains(why));
    assert!(line.is_some(), "{path}, {to}: {nouns}, {why}, not in: {e}");
}

/// The first language read; what the others lack is in the next test.
const EN: &str = "lang/en/nouns.ron";
const CLASS: &str = "archetypes/dirgewrought/archetype.ron";
const CARDS: &str = "archetypes/dirgewrought/cards.ron";

#[test]
fn an_unknown_tag_or_race_is_an_error() {
    let tag = "no tag 'nobody'";
    let race = "no race 'nobody'";
    let cards = [
        (
            "archetypes: [\"dirgewrought\"]",
            "archetypes: [\"nobody\"]",
            tag,
        ),
        ("race: Some(\"machine\")", "race: Some(\"nobody\")", race),
    ];
    for (from, to, why) in cards {
        refused(CARDS, from, to, EN, why);
    }
    // In a filter of each kind.
    let tagged = "(archetype: Some(\"nobody\"))";
    let raced = "(race: Some(\"nobody\"))";
    let or = "(or: [(or: [(archetype: Some(\"nobody\"))])])";
    let materials = format!("materials: Some((count: 1, filter: {tagged})), ");
    let one = format!("materials: Some((count: 1, filter: (), with_one: Some({raced}))), ");
    let other = format!(
        "materials: Some((count: 1, filter: (), or: Some((count: 1, filter: {tagged})))), "
    );
    let effect = format!("effects: [(trigger: OnSummon, action: SearchDeck({raced}))], ");
    let nested = format!("effects: [(trigger: OnSummon, action: SearchDeck({or}))], ");
    let one_of = format!("effects: [(trigger: OnSummon, action: OneOf([SearchDeck({tagged})]))], ");
    let cost = format!(
        "effects: [(trigger: OnSummon, action: Draw(1), cost: Some(Discard(count: 1, filter: {tagged})))], "
    );
    let in_cards = [
        (materials, tag),
        (one, race),
        (other, tag),
        (effect, race),
        (nested, tag),
        (one_of, tag),
        (cost, tag),
    ];
    for (field, why) in in_cards {
        let card = format!("(id: \"x\", kind: Monster, {field}), ");
        let why = format!("{why} (generic.ron: 'x')");
        refused(
            "generic.ron",
            "staples: [",
            &format!("staples: [{card}"),
            EN,
            &why,
        );
    }
    let power = format!("powers: [(id: \"x\", actions: [SearchDeck({tagged})]), ");
    refused(
        CLASS,
        "powers: [",
        &power,
        EN,
        &format!("{tag} ({CLASS}: 'x')"),
    );
    let relic = format!(
        "relics: [(id: \"x\", effect: Some(StartInGraveyard(count: 1, filter: {raced}))), "
    );
    refused(
        CLASS,
        "relics: [",
        &relic,
        EN,
        &format!("{race} ({CLASS}: 'x')"),
    );
    let why = format!("{race} (generic.ron: 'x')");
    refused("generic.ron", "relics: [", &relic, EN, &why);
}

#[test]
fn a_language_has_every_noun_and_no_other() {
    for file in [EN, "lang/fr/nouns.ron"] {
        refused(file, "\"gleaner\"", "\"sower\"", file, "no tag 'gleaner'");
        refused(
            file,
            "\"gleaner\"",
            "\"sower\"",
            file,
            "no card has the tag 'sower'",
        );
        refused(file, "\"fairy\"", "\"elf\"", file, "no race 'fairy'");
        refused(
            file,
            "\"fairy\"",
            "\"elf\"",
            file,
            "no card has the race 'elf'",
        );
        let empty = "the tag 'antlered' has an empty form";
        refused(
            file,
            "(one: \"",
            "(one: \"\", many: \"x\"), //",
            file,
            empty,
        );
        refused(
            file,
            "(one: \"",
            "(many: \"\", one: \"x\"), //",
            file,
            empty,
        );
        refused(file, "(one: \"", "(one: \"x\"), //", file, "many");
        refused(file, "(one: \"", "(few: \"x\", one: \"", file, "few");
        refused(file, "tags: {", "colors: {}, tags: {", file, "colors");
    }
}

#[test]
fn a_language_has_every_noun_of_filters() {
    for file in [EN, "lang/fr/nouns.ron"] {
        let (from, to) = ("\"field_spell\"", "\"moor_spell\"");
        refused(file, from, to, file, "no noun 'field_spell'");
        let why = "no filter has the noun 'moor_spell'";
        refused(file, from, to, file, why);
        let empty = "\"trap\": (many: \"\", one: \"x\"), //";
        let why = "the noun 'trap' has an empty form";
        refused(file, "\"trap\":", empty, file, why);
        // A tag or a race has no gender.
        let from = "\"burrower\": (";
        let to = format!("{from}feminine: true, ");
        refused(file, from, &to, file, "feminine");
    }
}

#[test]
fn the_plural_is_written() {
    let c = edited("lang/en/nouns.ron", "\"Gleaners\"", "\"Gleanfolk\"").expect("loads");
    let l = c.language(crate::Lang::En);
    assert_eq!(
        (l.tag("gleaner", false), l.tag("gleaner", true)),
        ("Gleaner", "Gleanfolk")
    );
    assert_eq!(l.race("winged_beast", true), "Winged Beasts");
    assert_eq!(l.race("unknown", true), "unknown");
}
