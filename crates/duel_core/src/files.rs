//! Where the data files are read from: a folder, or a list built into the program (the web has no disk).

use serde::Deserialize;
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

/// The files of `data/`. Paths are relative to it, with `/`.
pub(crate) enum Files<'a> {
    Folder(PathBuf),
    /// Path and text.
    #[cfg_attr(
        not(any(test, feature = "embedded")),
        expect(dead_code, reason = "built by the embedded data and the tests only")
    )]
    Listed(&'a [(&'a str, &'a str)]),
}

impl Files<'_> {
    /// How the file is named in errors.
    pub fn name(&self, path: &str) -> String {
        match self {
            Files::Folder(root) => root.join(path).display().to_string(),
            Files::Listed(_) => path.to_owned(),
        }
    }

    pub fn read(&self, path: &str) -> Result<String, String> {
        match self {
            Files::Folder(root) => {
                fs::read_to_string(root.join(path)).map_err(|e| format!("{}: {e}", self.name(path)))
            }
            Files::Listed(files) => files
                .iter()
                .find(|(p, _)| *p == path)
                .map(|(_, text)| (*text).to_owned())
                .ok_or_else(|| format!("{path}: not in the program")),
        }
    }

    pub fn exists(&self, path: &str) -> bool {
        match self {
            Files::Folder(root) => root.join(path).exists(),
            Files::Listed(files) => files.iter().any(|(p, _)| *p == path),
        }
    }

    /// The names of the folders in `dir`, sorted, without those starting with `_` or `.`.
    pub(crate) fn subfolders(&self, dir: &str) -> Result<Vec<String>, String> {
        let mut out = BTreeSet::new();
        match self {
            Files::Folder(root) => {
                let Ok(entries) = fs::read_dir(root.join(dir)) else {
                    return Ok(Vec::new());
                };
                for e in entries {
                    let p = e.map_err(|e| e.to_string())?.path();
                    if let (true, Some(name)) = (p.is_dir(), p.file_name()) {
                        out.insert(name.to_string_lossy().into_owned());
                    }
                }
            }
            Files::Listed(files) => {
                out.extend(files.iter().filter_map(|(p, _)| {
                    let (name, _) = p.strip_prefix(dir)?.strip_prefix('/')?.split_once('/')?;
                    Some(name.to_owned())
                }));
            }
        }
        out.retain(|n| !n.starts_with(['_', '.']));
        Ok(out.into_iter().collect())
    }
}

pub(crate) fn parse<T: for<'de> Deserialize<'de>>(files: &Files, path: &str) -> Result<T, String> {
    ron::from_str(&files.read(path)?).map_err(|e| format!("{}:{e}", files.name(path)))
}
