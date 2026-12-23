use super::*;
use crate::content::words::tests::edited;
use crate::lang::Languages;

phrases! { "Test";
enum Said {
    Draw { n: u8, card: Forms, by: String },
}}

fn carte(feminine: bool) -> Forms {
    Forms {
        one: "carte".into(),
        many: "cartes".into(),
        feminine,
    }
}

fn read(phrase: &str, n: u8, feminine: bool, mood: Mood) -> String {
    let l = Languages::default();
    let said = Said::Draw {
        n,
        card: carte(feminine),
        by: "{n}".into(),
    };
    let line = said.line(l.get(Lang::Fr));
    line.read(&parts(phrase).expect("a phrase"), mood)
}

#[test]
fn a_phrase_agrees() {
    let one = |p| read(p, 1, false, Mood::Do);
    let many = |p| read(p, 2, true, Mood::Can);
    assert_eq!(one("{n} {card} {cards}"), "1 carte cartes");
    assert_eq!(one("{n} {what}"), "1 carte");
    assert_eq!(many("{n} {what}"), "2 cartes");
    assert_eq!(many("{Cards}, {What}, {Card}"), "Cartes, Cartes, Carte");
    assert_eq!(one("<piochez|piocher> [n:une|{n}]"), "piochez une");
    assert_eq!(many("<piochez|piocher> [n:une|{n}]"), "piocher 2");
    assert_eq!(one("<|effet : >fin"), "fin");
    assert_eq!(many("<|effet : >fin"), "effet : fin");
    assert_eq!(one("[card:d'un|d'une] {card}"), "d'un carte");
    assert_eq!(many("[card:d'un|d'une] {card}"), "d'une carte");
    // None is many, as in the rest of the game.
    assert_eq!(read("{n} {what}", 0, false, Mood::Do), "0 cartes");
}

#[test]
fn a_value_is_not_read_again() {
    assert_eq!(read("{by} <{by}|>", 1, false, Mood::Do), "{n} {n}");
}

#[test]
fn a_wrong_phrase_is_said() {
    let wrong = |phrase| check::wrong(&Said::KEYS[0], phrase).join("; ");
    for right in [
        "{n} {what} {by}",
        "[n:une|{n}] {cards} {by}",
        "<{n} {card}|{n} {cards}> {By}",
        "{by} [card:{n}|{n}] {what}",
    ] {
        assert_eq!(wrong(right), "", "{right}");
    }
    for (phrase, why) in [
        ("", "is empty"),
        ("{n} {what}", "doesn't always have the value 'by'"),
        ("{by} {n}", "doesn't always have the value 'card'"),
        ("{by} {what}", "doesn't always have the value 'n'"),
        ("{by} {cards} [n:a|b]", "doesn't always have the value 'n'"),
        ("<{n}|> {what} {by}", "doesn't always have the value 'n'"),
        (
            "[card:{n}|] {what} {by}",
            "doesn't always have the value 'n'",
        ),
        ("{n} {what} {by} {x}", "has no value 'x'"),
        ("{n} {what} {by} {bys}", "has no value 'bys'"),
        ("{n} {what} {by} {}", "has no value ''"),
        ("{n} {what} {by} [x:a|b]", "has no value 'x' to agree with"),
        (
            "{n} {what} {by} [by:a|b]",
            "has no value 'by' to agree with",
        ),
        ("{n} {what} {by} [n:a]", "without a '|'"),
        ("{n} {what} {by} <a>", "without a '|'"),
        ("{n} {what} {by} [a|b]", "without a value"),
        ("{n} {what} {by} <a|b", "without its '>'"),
        ("{n} {what} {by} [n:a|b", "without its ']'"),
        ("{n} {what} {by} <a|b|c>", "a bracket too many"),
        ("{n} {what} {by} <a|[n:b|c]>", "a bracket too many"),
        ("{n} {what} {by} a]", "a bracket too many"),
        ("{n} {what} {by} {", "a bracket too many"),
    ] {
        assert!(wrong(phrase).contains(why), "{phrase}: {}", wrong(phrase));
    }
}

#[test]
fn a_wrong_file_is_named() {
    for lang in Lang::ALL {
        let path = lang.file("describe.ron");
        for (from, to, why) in [
            ("\"Or\": ", "\"Nor\": ", "Filter.Or is missing"),
            ("\"Or\": ", "\"Nor\": ", "Filter.Nor is unknown"),
            ("{first}", "{last}", "Filter.Or has no value 'last'"),
        ] {
            let e = edited(&path, from, to).expect_err(why);
            assert!(e.contains(&format!("{path}: {why}")), "{why} not in {e}");
        }
    }
}
