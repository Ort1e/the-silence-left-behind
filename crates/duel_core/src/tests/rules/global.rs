//! Global rules that need code: the data files, many seeds, random games. The rules themselves are scenarios
//! (`crates/duel_core/scenarios/`).

use super::*;
use crate::Lang;
use crate::content::tests::{collect, repository};

/// The templates, copied where they say, load with the rest: the ids of the two files match.
#[test]
fn templates_load() {
    let mut files = Vec::new();
    collect(&repository(), "", &mut files);
    for lang in Lang::ALL {
        let text = |path: &str| files.iter().find(|(p, _)| p == path).expect(path).1.clone();
        let template = text(&format!("_templates/{}", lang.file("nouns.ron")));
        let lines = template.lines().filter(|l| l.trim().starts_with('"'));
        let tags = format!("tags: {{{}", lines.collect::<String>());
        let path = lang.file("nouns.ron");
        let nouns = text(&path).replacen("tags: {", &tags, 1);
        files.retain(|(p, _)| *p != path);
        files.push((path, nouns));
    }
    for (path, _) in &mut files {
        for (kind, folder, id) in [
            ("archetype", "archetypes", "my_archetype"),
            ("enemy", "enemies", "my_enemy"),
        ] {
            for lang in ["", "lang/en/"] {
                if let Some(file) = path.strip_prefix(&format!("_templates/{lang}{kind}/")) {
                    *path = format!("{lang}{folder}/{id}/{file}");
                }
            }
        }
    }
    let list: Vec<_> = files.iter().map(|(p, t)| (&**p, &**t)).collect();
    let c = Content::from_list(&list).expect("the templates load");
    let a = c.archetype("my_archetype").expect("an archetype");
    assert_eq!(c.archetype_name(Lang::En, a), "My Archetype");
    let e = c.enemy("my_enemy").expect("an enemy");
    assert_eq!(c.enemy_name(Lang::En, e), "My Enemy");
    let tag = c.language(Lang::En).tag("my_enemy", true);
    assert_eq!(tag, "My Enemies");
    assert!(!c.cards_from("archetypes/my_archetype").is_empty());
    assert!(!c.cards_from("enemies/my_enemy").is_empty());
}

#[test]
fn starter_deck_matches_design_doc() {
    let c = test_content();
    let a = c.archetype("dirgewrought").unwrap();
    let deck = c.expand(&a.starter.main);
    assert_eq!(deck.len(), 12);
    assert_eq!(
        deck.iter()
            .filter(|&&x| c.cards.get(x).kind == Kind::Monster)
            .count(),
        7
    );
    assert_eq!(c.expand(&a.starter.extra).len(), 1);
}

#[test]
fn first_player_is_random_from_seed() {
    let c = test_content();
    let firsts: Vec<bool> = (1..40)
        .map(|s| {
            fight(c, "dirgewrought", "ringborn", s, None)
                .unwrap()
                .player_first
        })
        .collect();
    assert!(firsts.contains(&true) && firsts.contains(&false));
}

/// Plays many random games to make sure nothing panics and fights end.
#[test]
fn random_games_terminate() {
    let c = test_content();
    for seed in 1..200 {
        let enemy = if seed % 2 == 0 {
            "gleaners"
        } else {
            "ringborn"
        };
        let mut g = fight(c, "dirgewrought", enemy, seed, None).unwrap();
        let mut rng = Rng::new(seed * 7919);
        let mut steps = 0;
        while g.outcome.is_none() && steps < 2000 {
            let acts = g.legal_actions();
            let a = acts[rng.below(acts.len())].clone();
            g.apply(a).unwrap();
            steps += 1;
        }
        assert!(g.outcome.is_some(), "seed {seed} vs {enemy} did not finish");
    }
}
