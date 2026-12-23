//! Where the save is kept: a file, or the browser's storage.

use std::path::{Path, PathBuf};

/// The folder of the save, and its key in a browser.
const NAME: &str = "the-silence-left-behind";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Store {
    /// Nothing is kept (tests, pictures).
    #[default]
    None,
    File(PathBuf),
    Browser,
    /// Tests: a file that refuses a text of more than this many bytes, like a full browser storage.
    #[cfg(test)]
    Small(PathBuf, usize),
}

impl Store {
    /// `$THE_SILENCE_LEFT_BEHIND_SAVE` if set (a file), else the user's data folder.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn user() -> Store {
        file_from(
            |name| std::env::var_os(name).map(PathBuf::from),
            cfg!(windows),
        )
        .map_or(Store::None, Store::File)
    }

    #[cfg(target_arch = "wasm32")]
    pub fn user() -> Store {
        Store::Browser
    }

    /// Where the player's reports go: beside the save. `None` where there is no file.
    pub(super) fn reports_dir(&self) -> Option<PathBuf> {
        match self {
            Store::File(path) => path.parent().map(|dir| dir.join("reports")),
            _ => None,
        }
    }

    /// `None`: nothing saved yet.
    pub(super) fn read(&self) -> Result<Option<String>, String> {
        match self {
            Store::None => Ok(None),
            Store::File(path) => match std::fs::read(path) {
                // A text that isn't one is a damaged save, not a reading error.
                Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e.to_string()),
            },
            Store::Browser => browser::read(NAME),
            #[cfg(test)]
            Store::Small(path, _) => Store::File(path.clone()).read(),
        }
    }

    /// The old save stays whole if this fails.
    pub(super) fn write(&self, text: &str) -> Result<(), String> {
        match self {
            Store::None => Ok(()),
            Store::File(path) => write_file(path, text).map_err(|e| e.to_string()),
            Store::Browser => browser::write(NAME, text),
            #[cfg(test)]
            Store::Small(_, most) if text.len() > *most => Err("the storage is full".to_owned()),
            #[cfg(test)]
            Store::Small(path, _) => Store::File(path.clone()).write(text),
        }
    }

    /// Keeps `text`, the damaged save, elsewhere: where it is then.
    pub(super) fn set_aside(&self, text: &str) -> Result<String, String> {
        match self {
            Store::None => Ok(String::new()),
            Store::File(path) => {
                let to = path.with_extension("bad.ron");
                // The bytes themselves, not what could be read of them.
                std::fs::rename(path, &to).map_err(|e| e.to_string())?;
                Ok(to.display().to_string())
            }
            Store::Browser => {
                let to = format!("{NAME}.bad");
                browser::write(&to, text)?;
                Ok(to)
            }
            #[cfg(test)]
            Store::Small(path, _) => Store::File(path.clone()).set_aside(text),
        }
    }
}

/// Written beside, then put in place: a crash in between leaves the old save.
fn write_file(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let new = path.with_extension("new.ron");
    std::fs::write(&new, text)?;
    std::fs::rename(&new, path)
}

/// The save file, from the environment; `None` if it names no folder.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn file_from(var: impl Fn(&str) -> Option<PathBuf>, windows: bool) -> Option<PathBuf> {
    let var = |name| var(name).filter(|p| !p.as_os_str().is_empty());
    if let Some(file) = var("THE_SILENCE_LEFT_BEHIND_SAVE") {
        return Some(file);
    }
    let dir = if windows {
        var("APPDATA")
    } else {
        // Only an absolute path counts (XDG).
        var("XDG_DATA_HOME")
            .filter(|p| p.is_absolute())
            .or_else(|| var("HOME").map(|home| home.join(".local/share")))
    };
    dir.map(|d| d.join(NAME).join("save.ron"))
}

#[cfg(target_arch = "wasm32")]
mod browser {
    fn storage() -> Result<web_sys::Storage, String> {
        web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .ok_or_else(|| "the browser refuses to store anything".to_owned())
    }

    pub fn read(key: &str) -> Result<Option<String>, String> {
        let text = storage()?.get_item(key);
        text.map_err(|_| "the browser's storage can't be read".to_owned())
    }

    pub fn write(key: &str, text: &str) -> Result<(), String> {
        let done = storage()?.set_item(key, text);
        done.map_err(|_| "the browser's storage is full or refused".to_owned())
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod browser {
    const NONE: &str = "there is no browser";

    pub fn read(_: &str) -> Result<Option<String>, String> {
        Err(NONE.to_owned())
    }

    pub fn write(_: &str, _: &str) -> Result<(), String> {
        Err(NONE.to_owned())
    }
}
