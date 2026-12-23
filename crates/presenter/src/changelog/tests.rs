use super::*;

const SAMPLE: &str = "# Changelog

Above the releases.

## Unreleased

- Not out yet.

## 1.10.0 - 2027-03-01

- **Ten**: a line
  that goes on.
- `Two` lines.

## 1.9.0 - 2027-02-01

The intro of 1.9,
on two lines.

- One item.

Since the beta:

- Another.

## 1.0.0 - 2026-11-27

- First.
";

#[test]
fn numbered_releases_only_newest_first() {
    let all = parse(SAMPLE);
    let versions: Vec<&str> = all.iter().map(|r| r.version.as_str()).collect();
    assert_eq!(versions, ["1.10.0", "1.9.0", "1.0.0"]);
    assert_eq!(all[0].title, "1.10.0 - 2027-03-01");
    assert_eq!(
        all[0].lines,
        [
            Line::Item("Ten: a line that goes on.".into()),
            Line::Item("Two lines.".into()),
        ]
    );
    assert_eq!(
        all[1].lines,
        [
            Line::Text("The intro of 1.9, on two lines.".into()),
            Line::Item("One item.".into()),
            Line::Text("Since the beta:".into()),
            Line::Item("Another.".into()),
        ]
    );
}

#[test]
fn versions_compare_number_by_number() {
    assert_eq!(compare("1.10.0", "1.9.0"), Ordering::Greater);
    assert_eq!(compare("1.0", "1.0.0"), Ordering::Equal);
    assert_eq!(compare("v2.0.0", "1.99.99"), Ordering::Greater);
    assert_eq!(compare("1.1.0-beta", "1.1.0"), Ordering::Equal);
    assert_eq!(compare("0.9", "1.0.0"), Ordering::Less);
}

#[test]
fn since_lists_what_is_newer_than_seen_up_to_the_game() {
    let all = parse(SAMPLE);
    let versions = |seen: &str, current: &str| -> Vec<String> {
        since(&all, seen, current)
            .iter()
            .map(|r| r.version.clone())
            .collect()
    };
    assert_eq!(versions("1.0.0", "1.10.0"), ["1.10.0", "1.9.0"]);
    assert_eq!(versions("1.9.0", "1.10.0"), ["1.10.0"]);
    assert_eq!(versions("1.0.0", "1.9.0"), ["1.9.0"], "not past the game");
    assert!(versions("1.10.0", "1.10.0").is_empty());
    assert!(versions("2.0.0", "1.10.0").is_empty(), "a newer save");
}

#[test]
fn a_long_release_is_cut_in_pages() {
    let all = parse(SAMPLE);
    let refs: Vec<&Release> = all.iter().collect();
    let roomy = pages(&refs, 100, 40);
    assert_eq!(roomy.len(), 3, "one page per release");
    // Two rows a line (one of text, one gap) and two for the title: one line a page.
    let tight = pages(&refs, 100, 4);
    assert_eq!(tight.len(), 2 + 4 + 1);
    assert!(tight.iter().all(|p| p.lines.len() == 1));
    assert_eq!(tight[2].release.version, "1.9.0");
}

#[test]
fn the_game_s_changelog_reads() {
    let all = releases();
    assert!(all.iter().any(|r| r.version == "1.0.0"));
    assert!(
        all.iter().all(|r| !r.lines.is_empty()),
        "a release says something"
    );
    assert!(
        all.windows(2)
            .all(|w| compare(&w[0].version, &w[1].version) == Ordering::Greater),
        "newest first, each once"
    );
    assert!(
        all.iter()
            .flat_map(|r| &r.lines)
            .all(|l| !l.text().contains("**")),
        "plain text"
    );
}

#[test]
fn a_first_line_in_italics_names_the_release() {
    let all = parse(
        "## 1.5.0 - 2027-01-01\n\n*The Curtain Rises*\n\n- One.\n\n## 1.4.0\n\n- *Not a name*\n",
    );
    assert_eq!(all[0].name.as_deref(), Some("The Curtain Rises"));
    assert_eq!(all[0].title, "1.5.0 · The Curtain Rises - 2027-01-01");
    assert_eq!(all[0].lines, [Line::Item("One.".into())]);
    assert_eq!(all[1].name, None);
    assert_eq!(all[1].title, "1.4.0");
    assert_eq!(label(&all, "1.5.0"), "1.5.0 · The Curtain Rises");
    assert_eq!(label(&all, "1.4.0"), "1.4.0");
}

#[test]
fn a_first_bullet_above_the_categories_is_the_summary() {
    let all = parse("## 1.6.0\n\n- All new.\n\n### Content\n\n- One.\n\n## 1.5.0\n\n- Old.\n");
    assert_eq!(
        all[0].lines,
        [
            Line::Text("All new.".into()),
            Line::Heading("Content".into()),
            Line::Item("One.".into()),
        ]
    );
    // No categories: a plain list, as before.
    assert_eq!(all[1].lines, [Line::Item("Old.".into())]);
}

#[test]
fn categories_are_headings_that_stay_with_their_first_line() {
    let all = parse("## 1.5.0\n\n### Content\n- One.\n\n### Bug fixes\n\n- Two.\n");
    assert_eq!(
        all[0].lines,
        [
            Line::Heading("Content".into()),
            Line::Item("One.".into()),
            Line::Heading("Bug fixes".into()),
            Line::Item("Two.".into()),
        ]
    );
    let refs: Vec<&Release> = all.iter().collect();
    // Room for the title and three lines: the second heading goes to the next page.
    let cut = pages(&refs, 100, 8);
    assert_eq!(cut.len(), 2);
    assert_eq!(cut[0].lines, &all[0].lines[..2]);
    assert_eq!(cut[1].lines, &all[0].lines[2..]);
    // Even with no room at all.
    let tight = pages(&refs, 100, 1);
    assert!(
        tight
            .iter()
            .all(|p| !matches!(p.lines.last(), Some(Line::Heading(_))))
    );
}

#[test]
fn the_game_s_categories_are_known_in_order_and_filled() {
    const ORDER: [&str; 4] = ["Content", "Changes", "Bug fixes", "Technical"];
    // Unreleased too, read as if it were out.
    for r in parse(&TEXT.replacen("## Unreleased", "## 999.0.0", 1)) {
        let mut last = None;
        for (i, line) in r.lines.iter().enumerate() {
            let Line::Heading(name) = line else {
                continue;
            };
            let at = ORDER.iter().position(|c| c == name);
            assert!(at.is_some(), "{}: unknown category {name}", r.version);
            assert!(at > last, "{}: {name} out of order", r.version);
            assert!(
                matches!(r.lines.get(i + 1), Some(Line::Item(_))),
                "{}: {name} is empty",
                r.version
            );
            last = at;
        }
    }
}
