//! One test per language and text size, so that a fault says where and they run side by side.
//! The text size scales every font of the process: each test runs its cell in a process of its own (the
//! test binary again, told the cell by its environment). A cell that passed is not run again until
//! the game's code, data or assets change (`target/every_screen/`; `EVERY_SCREEN_FRESH=1` forgets it).

use super::openers::CASES;
use super::{checks, opened, restarted, states, test_content};
use duel_core::Lang;
use presenter::save::TextSize;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The window every case is laid out in.
pub(crate) const WINDOW: (u32, u32) = (1920, 1080);

/// The cell a child process runs: `language,percent`.
const CELL: &str = "EVERY_SCREEN_CELL";

/// The text size of this process's cell.
pub(super) fn text_size() -> TextSize {
    let cell = std::env::var(CELL).unwrap_or_default();
    let percent = cell.rsplit(',').next().unwrap_or_default();
    TextSize::ALL
        .into_iter()
        .find(|s| percent == s.percent().to_string())
        .unwrap_or_default()
}

/// Every case and state of the cell, in this process: all faults at once.
fn run_cell(lang: Lang) -> Vec<String> {
    let c = test_content();
    let mut app = opened(c, WINDOW, lang);
    let mut bad = Vec::new();
    let mut first = true;
    for case in CASES {
        // The window's first case finds it as `opened` left it.
        if !std::mem::take(&mut first) {
            restarted(&mut app, c, lang);
        }
        for (check, fault) in checks::all(&mut app, case) {
            bad.push(format!("{}: {check}: {fault}", case.name));
        }
    }
    bad.extend(states::all(c, WINDOW, lang));
    bad
}

/// What the cell's result depends on: the files of the game, by name, size and date.
fn inputs() -> u64 {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut hash = DefaultHasher::new();
    let mut todo: Vec<PathBuf> = ["client", "presenter", "duel_core", "cardgen"]
        .iter()
        .map(|c| root.join("crates").join(c))
        .chain([root.join("data"), root.join("Cargo.lock")])
        .collect();
    while let Some(path) = todo.pop() {
        let Ok(meta) = std::fs::metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            if let Ok(entries) = std::fs::read_dir(&path) {
                let mut names: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
                names.sort();
                todo.extend(names);
            }
            continue;
        }
        path.hash(&mut hash);
        meta.len().hash(&mut hash);
        meta.modified().ok().hash(&mut hash);
    }
    hash.finish()
}

fn stamp(cell: &str) -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"),
        PathBuf::from,
    );
    target.join("every_screen").join(cell)
}

/// The test of one cell: asks the child process for the result, unless it passed with these inputs.
fn cell(lang: Lang, text: TextSize) {
    let name = format!("{},{}", lang.code(), text.percent());
    if std::env::var_os(CELL).is_some() {
        return;
    }
    let (stamp, now) = (stamp(&name), inputs().to_string());
    let fresh = std::env::var_os("EVERY_SCREEN_FRESH").is_some();
    if !fresh && std::fs::read_to_string(&stamp).is_ok_and(|s| s == now) {
        return;
    }
    let me = std::env::current_exe().expect("this test binary");
    let run = Command::new(me)
        .args([
            "--exact",
            "tests::every_screen::cells::child",
            "--nocapture",
        ])
        .env(CELL, &name)
        .output()
        .expect("the test binary runs");
    let said = String::from_utf8_lossy(&run.stdout);
    let faults: Vec<&str> = said
        .lines()
        .filter_map(|l| l.strip_prefix("FAULT "))
        .collect();
    assert!(
        run.status.success() && faults.is_empty(),
        "{} faults at {name}:\n{}\n{}",
        faults.len(),
        faults.join("\n"),
        // Without a fault it stopped before the end: why is on the error side.
        if faults.is_empty() {
            String::from_utf8_lossy(&run.stderr)
        } else {
            "".into()
        },
    );
    let _ = std::fs::create_dir_all(stamp.parent().expect("a folder"));
    let _ = std::fs::write(stamp, now);
}

/// Run by `cell` in a child process: prints the faults of the cell it is told.
#[test]
fn child() {
    let Ok(cell) = std::env::var(CELL) else {
        return;
    };
    let mut parts = cell.split(',');
    let code = parts.next();
    let lang = Lang::ALL.into_iter().find(|l| Some(l.code()) == code);
    for fault in run_cell(lang.expect("a language")) {
        println!("FAULT {fault}");
    }
}

macro_rules! cells {
    ($($test:ident: $lang:ident, $text:ident;)*) => {$(
        #[test]
        fn $test() {
            cell(Lang::$lang, TextSize::$text);
        }
    )*};
}

cells! {
    en_normal: En, Normal;
    en_large: En, Large;
    en_larger: En, Larger;
    fr_normal: Fr, Normal;
    fr_large: Fr, Large;
    fr_larger: Fr, Larger;
}
