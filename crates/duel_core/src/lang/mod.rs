//! The language of the text the player reads. Saved with the progress; the rules never look at it.
//! It knows nothing of the cards nor of the content: `content::words` reads it for them.

pub(crate) mod help;
pub mod keys;
mod language;
pub(crate) mod nouns;
pub(crate) mod phrases;
pub mod releases;
mod texts;
pub(crate) mod tutorial;
pub(crate) mod words;
pub(crate) mod written;

pub use help::{HelpSectionWords, HelpWords};
pub use language::{Language, Languages};
pub use nouns::Noun;
pub use texts::Texts;
pub use tutorial::TutorialWords;

use serde::{Deserialize, Serialize};

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum Lang {
    #[default]
    En,
    Fr,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::En, Lang::Fr];

    /// The language's own name.
    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Fr => "français",
        }
    }

    /// Its short name, the one of its folder.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Fr => "fr",
        }
    }

    /// A file of `data/`, in this language.
    pub fn file(self, path: &str) -> String {
        format!("lang/{}/{path}", self.code())
    }

    /// The one the language button switches to.
    pub fn next(self) -> Lang {
        match self {
            Lang::En => Lang::Fr,
            Lang::Fr => Lang::En,
        }
    }
}
