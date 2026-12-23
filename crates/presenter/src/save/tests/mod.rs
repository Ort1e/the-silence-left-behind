use super::*;
use std::path::PathBuf;

/// A folder of its own, removed at the end.
pub(crate) struct Folder(PathBuf);

impl Folder {
    pub fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("silence-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Folder(dir)
    }

    pub fn file(&self) -> PathBuf {
        self.0.join("deep/save.ron")
    }

    pub fn store(&self) -> Store {
        Store::File(self.file())
    }

    pub fn put(&self, text: impl AsRef<[u8]>) {
        std::fs::create_dir_all(self.file().parent().expect("a folder")).expect("made");
        std::fs::write(self.file(), text).expect("written");
    }

    pub fn text(&self) -> Option<String> {
        std::fs::read_to_string(self.file()).ok()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

mod analytics;
mod journals;
mod news;
mod settings;
mod store;
