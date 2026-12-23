//! The patch notes screen; the notes themselves stay in English (`crate::changelog`), the names of the releases don't.

use super::Voice;
use crate::changelog::Release;
use duel_core::lang::releases::release_name;

super::keys::keys! { "Notes";
pub enum Notes {
    /// The menu's button that opens every release: the game's version.
    Open { version: String },
    /// The same button when the release has a name.
    OpenNamed { version: String, name: String },
    /// Every release.
    Title,
    /// Shown once after an update.
    News { version: String },
    /// Only in another language than English.
    InEnglish,
    Page { n: usize, all: usize },
    Previous,
    Next,
}}

impl Voice<'_> {
    /// The name of a release in this language (`data/lang/<code>/releases.ron`), else its English name.
    pub fn release_name(self, release: &Release) -> Option<String> {
        let english = release.name.as_deref();
        let written = release_name(&self.language().releases, &release.version);
        written.or(english).map(str::to_owned)
    }

    /// The release's heading with its name in this language: "1.5.0 · Le Rideau se lève - 2027-01-01".
    pub fn release_title(self, release: &Release) -> String {
        match (&release.name, self.release_name(release)) {
            (Some(english), Some(name)) => release.title.replacen(english, &name, 1),
            _ => release.title.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::keys::Say;

    #[test]
    fn keys_group_is_notes() {
        assert!(Notes::KEYS.iter().all(|k| k.group == "Notes"));
    }

    #[test]
    fn say_simple_variant() {
        let line = Notes::Title.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Notes");
        assert_eq!(line.name, "Title");
        assert!(line.values.is_empty());
    }

    #[test]
    fn say_variant_with_string_field() {
        let line = Notes::Open {
            version: "1.5.0".to_string(),
        }
        .line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Notes");
        assert_eq!(line.name, "Open");
        assert_eq!(line.values.len(), 1);
        assert_eq!(line.values[0].0, "version");
        assert_eq!(line.values[0].1, "1.5.0");
    }

    #[test]
    fn say_variant_with_multiple_fields() {
        let line = Notes::OpenNamed {
            version: "1.5.0".to_string(),
            name: "The Curtain Rises".to_string(),
        }
        .line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Notes");
        assert_eq!(line.name, "OpenNamed");
        assert_eq!(line.values.len(), 2);
        assert_eq!(line.values[0].0, "version");
        assert_eq!(line.values[0].1, "1.5.0");
        assert_eq!(line.values[1].0, "name");
        assert_eq!(line.values[1].1, "The Curtain Rises");
    }
}
