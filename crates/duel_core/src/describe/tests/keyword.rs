use crate::card::CardDef;
use crate::describe::*;
use crate::lang::Language;
use crate::{Content, Lang};

/// The word each keyword has in a card's text or type line (lowercase).
fn words(k: Keyword) -> [&'static str; 2] {
    match k {
        Keyword::Erode => ["erode ", "érod"],
        Keyword::TagOut => ["tag", "relais"],
        Keyword::Emerge => ["emerge", "émerge"],
        // The same word: the reminder differs with the side that holds the card.
        Keyword::Quick | Keyword::EnemyQuick => ["quick: ", "rapide : "],
        Keyword::Piercing => ["piercing", "perforants"],
        Keyword::Herald => ["herald monster", "héraut"],
        Keyword::Vestiges => ["vestiges", "vestiges"],
        Keyword::Pool => ["pool", "réserve"],
    }
}

fn shown(l: &Language, d: &CardDef) -> String {
    // "non-herald" in the materials of an Accord is about other cards.
    let text = match d.materials {
        Some(_) => d.effects.iter().map(|e| effect_text(l, e)).collect(),
        None => card_text(l, d, d.enemy),
    };
    format!("{}. {text}", kind_text(l, d)).to_lowercase()
}

/// A card explains the keywords it uses, in both languages, and no other.
#[test]
fn a_card_has_the_keywords_it_says() {
    let c = Content::load_default().expect("data/ should load");
    let mut seen: Vec<Keyword> = Vec::new();
    for d in c.cards.cards.iter().filter(|d| !d.draft) {
        let has = keywords(d, d.enemy);
        let quick = |k: &Keyword| matches!(k, Keyword::Quick | Keyword::EnemyQuick);
        for k in Keyword::ALL {
            let said = if quick(&k) {
                has.iter().any(quick)
            } else {
                has.contains(&k)
            };
            for (lang, word) in [Lang::En, Lang::Fr].into_iter().zip(words(k)) {
                let text = shown(c.language(lang), d);
                assert_eq!(said, text.contains(word), "{k:?}: {text}");
            }
        }
        // Read on the other side: a class card in an enemy's pool gets the enemy's reminder.
        let other = keywords(d, !d.enemy);
        assert_eq!(
            other.contains(&Keyword::EnemyQuick),
            !d.enemy && has.contains(&Keyword::Quick),
            "{}",
            d.id
        );
        seen.extend(has);
        seen.extend(other);
    }
    for k in Keyword::ALL {
        assert!(seen.contains(&k), "no card has {k:?}");
        let says = |lang| keyword_text(c.language(lang), k);
        assert_ne!(says(Lang::En), says(Lang::Fr));
    }
}
