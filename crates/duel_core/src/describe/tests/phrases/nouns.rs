//! The cards a filter selects, the tags and the races.

use super::*;
use crate::describe::*;

/// One and many, as a card then as a monster.
fn forms(l: &Language, f: &Filter) -> String {
    let say = |noun, plural| filter_text(l, f, noun, plural);
    let (card, monster) = (Noun::Card, Noun::Monster);
    [
        say(card, false),
        say(card, true),
        say(monster, false),
        say(monster, true),
    ]
    .join(" | ")
}

/// What a filter can set beside its names.
fn flags() -> Vec<(&'static str, Filter)> {
    // A new field doesn't compile: give it its line.
    let Filter {
        archetype: _,
        race: _,
        monster: _,
        spell: _,
        continuous: _,
        field_spell: _,
        spell_or_trap: _,
        not_cortege: _,
        cortege: _,
        trap: _,
        or: _,
    } = any();
    let flags = [
        "monster",
        "spell",
        "continuous",
        "field_spell",
        "spell_or_trap",
        "not_cortege",
        "cortege",
        "trap",
    ];
    let set = |flag| ron::from_str(&format!("({flag}: true)")).expect("a filter");
    let mut out: Vec<_> = flags.into_iter().map(|f| (f, set(f))).collect();
    out.insert(0, ("none", any()));
    out
}

pub(super) fn add(book: &mut Book) {
    for (flag, filter) in flags() {
        let named = [
            ("any", None, None),
            ("tag", Some(TAG), None),
            ("plural_tag", Some(PLURAL_TAG), None),
            ("race", None, Some(RACE)),
            ("both", Some(TAG), Some(RACE)),
        ];
        for (names, archetype, race) in named {
            let f = Filter {
                archetype: archetype.map(str::to_owned),
                race: race.map(str::to_owned),
                ..filter.clone()
            };
            book.add(&format!("Filter.{names}.{flag}"), |l| forms(l, &f));
        }
    }
    let monster = Filter {
        monster: true,
        not_cortege: true,
        ..tag(TAG)
    };
    let field = Filter {
        field_spell: true,
        ..tag(PLURAL_TAG)
    };
    let mut two = race();
    two.or = vec![field.clone()];
    let mut three = monster;
    three.or = vec![race(), field];
    book.add("Filter.or.two", |l| forms(l, &two));
    book.add("Filter.or.three", |l| forms(l, &three));

    // By their English, which is the same whatever their ids are.
    let c = book.content.clone();
    let cards = || c.cards.cards.iter();
    let by_text = |ids: Vec<&String>, say: fn(&Language, &str) -> String| {
        let pairs = ids
            .into_iter()
            .map(|id| (say(c.language(Lang::En), id), id.as_str()));
        pairs.map(|(a, b)| (a, b.to_owned())).collect()
    };
    let tags: BTreeSet<(String, String)> =
        by_text(cards().flat_map(|d| &d.archetypes).collect(), |l, id| {
            tag_text(l, id).to_owned()
        });
    for (english, id) in &tags {
        let bare = tag(id);
        book.add(&format!("Tag.{english}"), |l| {
            format!("{} | {}", tag_text(l, id), forms(l, &bare))
        });
    }
    let races: BTreeSet<(String, String)> = by_text(
        cards().filter_map(|d| d.race.as_ref()).collect(),
        |l, id| race_text(l, id).to_owned(),
    );
    for (english, id) in &races {
        let bare = Filter {
            race: Some(id.clone()),
            ..any()
        };
        book.add(&format!("Race.{english}"), |l| {
            format!("{} | {}", race_text(l, id), forms(l, &bare))
        });
    }
}
