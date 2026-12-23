//! A stable hash of what the data says: the same key on any machine and Rust version.

use crate::files::Files;
use crate::util::Fnv;
use std::collections::BTreeMap;

/// The files a fight or a run plays by, in a fixed order. Not `lang/` and `help.ron` (words don't change play), nor
/// `balance/` (what was measured on the data).
fn play_files(files: &Files) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = ["rules.ron", "events.ron", "biomes.ron", "generic.ron"]
        .map(str::to_owned)
        .to_vec();
    for (kind, def) in [("archetypes", "archetype.ron"), ("enemies", "enemy.ron")] {
        for id in files.subfolders(kind)? {
            let cards = format!("{kind}/{id}/cards.ron");
            if files.exists(&cards) {
                out.push(cards);
            }
            out.push(format!("{kind}/{id}/{def}"));
        }
    }
    Ok(out)
}

/// A hash of the play files' names and texts: the same from a folder or from the files built into the program.
pub(super) fn data_hash(files: &Files) -> Result<u64, String> {
    let mut h = Fnv::default();
    for path in play_files(files)? {
        h.eat(path.as_bytes());
        h.eat(&[0]);
        h.eat(files.read(&path)?.as_bytes());
        h.eat(&[0]);
    }
    Ok(h.finish())
}

/// A hash of what Mirror Bot chooses by: its card scores and its matchups, by value (the files' layout doesn't count).
pub(super) fn scores_hash(
    scores: &BTreeMap<String, Vec<f32>>,
    matchups: &BTreeMap<String, BTreeMap<String, Vec<f64>>>,
) -> u64 {
    let mut h = Fnv::default();
    for (doctrine, of_cards) in scores {
        h.eat(doctrine.as_bytes());
        for s in of_cards {
            h.eat(&s.to_bits().to_le_bytes());
        }
    }
    for (doctrine, by_enemy) in matchups {
        h.eat(doctrine.as_bytes());
        for (enemy, stages) in by_enemy {
            h.eat(enemy.as_bytes());
            for w in stages {
                h.eat(&w.to_bits().to_le_bytes());
            }
        }
    }
    h.finish()
}

#[cfg(test)]
mod tests {
    use crate::Content;
    use crate::content::tests::{collect, repository};

    fn files() -> Vec<(String, String)> {
        let mut out = Vec::new();
        collect(&repository(), "", &mut out);
        out
    }

    /// The content of `files` with `edit` applied to the text of `path`.
    fn edited(files: &[(String, String)], path: &str, edit: impl Fn(&str) -> String) -> Content {
        let list: Vec<(&str, String)> = files
            .iter()
            .map(|(p, t)| (p.as_str(), if p == path { edit(t) } else { t.clone() }))
            .collect();
        let list: Vec<(&str, &str)> = list.iter().map(|(p, t)| (*p, t.as_str())).collect();
        Content::from_list(&list).expect("the data loads")
    }

    #[test]
    fn the_folder_and_the_list_hash_alike() {
        let folder = Content::load(&repository()).expect("the data loads");
        let list = edited(&files(), "", str::to_owned);
        assert_eq!(folder.data_hash, list.data_hash);
        assert_eq!(folder.scores_hash, list.scores_hash);
    }

    #[test]
    fn words_keep_the_hash_and_play_changes_it() {
        let files = files();
        let base = edited(&files, "", str::to_owned);
        let words = edited(&files, "lang/en/text.ron", |t| format!("{t}\n// a comment"));
        assert_eq!(base.data_hash, words.data_hash);
        let rules = edited(&files, "rules.ron", |t| format!("{t}\n// a comment"));
        assert_ne!(base.data_hash, rules.data_hash);
        assert_eq!(base.scores_hash, rules.scores_hash);
    }

    #[test]
    fn a_score_changes_the_scores_hash_only() {
        let files = files();
        let base = edited(&files, "", str::to_owned);
        let id = files
            .iter()
            .find(|(p, _)| p == "balance/mirror.ron")
            .and_then(|(_, t)| {
                t.lines()
                    .find(|l| l.trim_start().starts_with('"') && !l.ends_with('{'))
            })
            .and_then(|l| l.split_once(':'))
            .map(|(id, _)| id.trim().to_owned())
            .expect("a score in mirror.ron");
        let scores = edited(&files, "balance/mirror.ron", |t| {
            t.replacen(&format!("{id}:"), &format!("{id}: 1000.0, //"), 1)
        });
        assert_ne!(base.scores_hash, scores.scores_hash);
        assert_eq!(base.data_hash, scores.data_hash);
    }
}
