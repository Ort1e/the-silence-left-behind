//! Lists the files built into the program: the rule scenarios always, `data/` with the `embedded` feature (web).

use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("set by cargo"));
    embed_scenarios(&out);
    if env::var_os("CARGO_FEATURE_EMBEDDED").is_none() {
        return;
    }
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR").expect("set by cargo")).join("../../data");
    let mut files = Vec::new();
    walk(&root, &mut files);
    files.sort();
    let mut list = String::from("&[\n");
    for f in files {
        let path = f.strip_prefix(&root).expect("under data/");
        let path = path.to_string_lossy().replace('\\', "/");
        let file = fs::canonicalize(&f).expect("a file");
        writeln!(list, "    ({path:?}, include_str!({file:?})),").expect("a string");
    }
    list.push_str("]\n");
    fs::write(out.join("data.rs"), list).expect("OUT_DIR can be written");
}

/// The rule scenarios (`scenarios/**/*.ron`), for the help's "Show me": keyed by their path without `.ron`.
fn embed_scenarios(out: &Path) {
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR").expect("set by cargo")).join("scenarios");
    let mut files = Vec::new();
    walk(&root, &mut files);
    files.sort();
    let mut list = String::from("&[\n");
    for f in files {
        let path = f.strip_prefix(&root).expect("under scenarios/");
        let key = path.with_extension("").to_string_lossy().replace('\\', "/");
        let file = fs::canonicalize(&f).expect("a file");
        writeln!(list, "    ({key:?}, include_str!({file:?})),").expect("a string");
    }
    list.push_str("]\n");
    fs::write(out.join("scenarios.rs"), list).expect("OUT_DIR can be written");
}

/// The `.ron` files, without the folders starting with `_` (templates) and what devtools measured in `balance/`.
fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    println!("cargo:rerun-if-changed={}", dir.display());
    for e in fs::read_dir(dir).expect("data/ can be read") {
        let p = e.expect("data/ can be read").path();
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        if p.is_dir() {
            if !name.starts_with(['_', '.']) {
                walk(&p, out);
            }
        } else if name.ends_with(".ron")
            && !name.starts_with("picks-")
            && !name.starts_with("matchups-")
        {
            out.push(p);
        }
    }
}
