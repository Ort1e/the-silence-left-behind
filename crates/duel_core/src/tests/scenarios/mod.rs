//! Rule scenarios: each file of `crates/duel_core/scenarios/` is one rule checked on one board, written in card ids
//! (format and player in `crate::scenario`, plan in docs/plans/done/rules-spec.md). One test plays them all and lists every
//! failure.

mod drafts;
mod refused;

use std::path::{Path, PathBuf};

pub(super) fn dir() -> PathBuf {
    crate::scenario::dir()
}

/// Every `.ron` file under `dir`, sorted, so failures always come in the same order.
pub(super) fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.expect("a readable entry").path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            files(&p, out);
        } else if p.extension().is_some_and(|x| x == "ron") {
            out.push(p);
        }
    }
}

#[test]
fn every_scenario_holds() {
    let content = crate::Content::load_default().expect("data/ should load");
    let root = dir();
    let mut paths = Vec::new();
    files(&root, &mut paths);
    assert!(!paths.is_empty(), "no scenario in {}", root.display());
    let mut failures = Vec::new();
    for p in &paths {
        let name = p.strip_prefix(&root).unwrap_or(p).display().to_string();
        let text = std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{name}: {e}"));
        let result = crate::scenario::Any::read(&text)
            .map_err(|e| format!("can't read it: {e}"))
            .and_then(|s| {
                s.check(&content)
                    .map_err(|e| format!("{} ({}): {e}", s.rule(), s.doc()))
            });
        if let Err(e) = result {
            failures.push(format!("{name}: {e}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} scenarios failed:\n{}",
        failures.len(),
        paths.len(),
        failures.join("\n")
    );
}

/// "Show me" plays a help line's scenario: every line naming a fight scenario finds it (a run's has none to show).
#[test]
fn every_help_line_with_a_fight_scenario_can_be_shown() {
    let content = crate::Content::load_default().expect("data/ should load");
    for section in &content.help.sections {
        for key in section.rules.iter().filter(|k| k.contains('/')) {
            let text =
                std::fs::read_to_string(dir().join(format!("{key}.ron"))).expect("a scenario");
            let fight = matches!(
                crate::scenario::Any::read(&text),
                Ok(crate::scenario::Any::Fight(_))
            );
            assert_eq!(crate::scenario::find(key).is_some(), fight, "{key}");
        }
    }
}
