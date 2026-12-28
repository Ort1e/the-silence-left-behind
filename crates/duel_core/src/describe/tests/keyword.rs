use crate::describe::*;
use crate::{Content, Lang};

fn terms(lang: Lang, text: &str, enemy: bool) -> Vec<(String, Keyword)> {
    let c = Content::load_default().expect("data/ should load");
    let parts = segments(c.language(lang), text, enemy);
    assert_eq!(parts.iter().map(|p| p.text).collect::<String>(), text);
    parts
        .into_iter()
        .filter_map(|p| Some((p.text.to_owned(), p.term?)))
        .collect()
}

#[test]
fn terms_are_whole_words_and_the_longest_form() {
    let said = |w: &str, k| (w.to_owned(), k);
    assert_eq!(
        terms(
            Lang::Fr,
            "Émergence : invoquez spécialement 1 Cortège-2. Posez, posément.",
            false
        ),
        [
            said("Émergence", Keyword::Emerge),
            said("invoquez spécialement", Keyword::SpecialSummon),
            said("Cortège", Keyword::Cortege),
            said("Posez", Keyword::Set),
        ]
    );
    assert_eq!(terms(Lang::En, "Settle the offset.", false), []);
}

#[test]
fn quick_reads_as_its_holder_has_it() {
    assert_eq!(terms(Lang::En, "Quick", false)[0].1, Keyword::Quick);
    assert_eq!(terms(Lang::En, "Quick", true)[0].1, Keyword::EnemyQuick);
}

/// Every keyword is found by each of its forms, in every language: a definition nobody can reach is dead.
#[test]
fn every_keyword_is_said_somewhere() {
    let c = Content::load_default().expect("data/ should load");
    for lang in Lang::ALL {
        let l = c.language(lang);
        let mut seen: Vec<Keyword> = Vec::new();
        for enemy in [false, true] {
            for d in c.cards.cards.iter().filter(|d| !d.draft) {
                let text = format!("{}. {}", kind_text(l, d), card_text(l, d, enemy));
                let found = segments(l, &text, enemy);
                seen.extend(found.iter().filter_map(|s| s.term));
            }
        }
        for k in Keyword::ALL {
            assert!(seen.contains(&k), "no card says {k:?} in {lang:?}");
        }
    }
}
