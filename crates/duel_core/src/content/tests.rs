use crate::{Content, Lang};
use std::path::Path;

pub fn collect(dir: &Path, prefix: &str, out: &mut Vec<(String, String)>) {
    for e in std::fs::read_dir(dir).expect("a folder") {
        let p = e.expect("an entry").path();
        let name = p.file_name().expect("a name").to_string_lossy();
        if p.is_dir() {
            collect(&p, &format!("{prefix}{name}/"), out);
        } else {
            let text = std::fs::read_to_string(&p).expect("a text file");
            out.push((format!("{prefix}{name}"), text));
        }
    }
}

/// Everything the content holds but where it comes from.
fn shown(c: &Content) -> String {
    let mut sources: Vec<_> = c.card_source.iter().collect();
    sources.sort();
    format!(
        "{:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {sources:?}",
        c.rules,
        c.mirror_scores,
        c.cards.cards,
        c.archetypes,
        c.enemies,
        c.events,
        c.biomes,
        c.relics,
        (Lang::ALL.map(|l| &c.texts[&l]), &c.cards.languages)
    )
}

pub fn repository() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

#[test]
fn a_list_loads_like_the_folder() {
    let root = repository();
    let mut files = Vec::new();
    collect(&root, "", &mut files);
    files.sort_by(|a, b| b.cmp(a)); // any order
    let list: Vec<_> = files
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    let listed = Content::from_list(&list).expect("the list loads");
    let disk = Content::load(&root).expect("the folder loads");
    assert!(!listed.enemies.is_empty());
    assert_eq!(shown(&listed), shown(&disk));
}

#[test]
fn a_missing_file_is_named() {
    let e = Content::from_list(&[]).expect_err("nothing there");
    assert!(e.contains("rules.ron"), "{e}");
}

/// `cargo test -p duel_core --features embedded`
#[cfg(feature = "embedded")]
#[test]
fn the_program_holds_the_repositorys_data() {
    let inside = Content::load_default().expect("loads");
    let disk = Content::load(&repository()).expect("loads");
    assert_eq!(shown(&inside), shown(&disk));
}
