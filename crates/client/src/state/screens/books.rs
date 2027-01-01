//! The book on screen, whichever it is: the one answer to which book is open, where, and what leads elsewhere in it.

use crate::look::books::Volume;
use crate::state::Fight;
use crate::target::{Go, NavGo};
use presenter::nav::Sheet;
use presenter::{BookLocation, Screen, view};

/// A book of the shelf that is on screen.
pub struct OpenBook {
    pub volume: Volume,
    pub at: BookLocation,
    /// How many entries it has, a double page each.
    pub entries: usize,
}

impl Volume {
    /// What takes it from the shelf.
    pub fn take(self) -> NavGo {
        match self {
            Volume::Gear => NavGo::Binder,
            Volume::Collection => NavGo::Collection,
            Volume::Powers => NavGo::Powers,
            Volume::Help => NavGo::Guide,
        }
    }

    /// What opens it at a location.
    pub fn go(self, at: BookLocation) -> Go {
        use BookLocation::{Contents, Cover, Page};
        Go::Nav(match (self, at) {
            (Volume::Gear, Cover) => NavGo::BinderCover,
            (Volume::Gear, Contents) => NavGo::BinderContents,
            (Volume::Gear, Page(i)) => NavGo::BinderPage(i),
            (Volume::Collection, Cover) => NavGo::CollectionCover,
            (Volume::Collection, Contents) => NavGo::CollectionContents,
            (Volume::Collection, Page(i)) => NavGo::CollectionPage(i),
            (Volume::Powers, Cover) => NavGo::PowersCover,
            (Volume::Powers, Contents) => NavGo::PowersContents,
            (Volume::Powers, Page(i)) => NavGo::PowersPage(i),
            (Volume::Help, Cover) => NavGo::GuideCover,
            (Volume::Help, Contents) => NavGo::GuideContents,
            (Volume::Help, Page(i)) => NavGo::GuideSection(i),
        })
    }
}

impl OpenBook {
    /// Where a turn forward or backward leads; `None` at either end of the book.
    pub fn turned(&self, forward: bool) -> Option<BookLocation> {
        let to = if forward {
            self.at.next(self.entries)
        } else {
            self.at.previous()
        };
        (to != self.at).then_some(to)
    }
}

impl Fight {
    pub fn open_book(&self) -> Option<OpenBook> {
        let s = &self.session;
        // The help lies over the screen it was opened from.
        let (volume, at, entries) = if s.nav.has(Sheet::Guide) {
            let sections = s.content.help.sections.len();
            (Volume::Help, s.pages.guide_location(), sections)
        } else {
            match s.screen {
                Screen::Collection => {
                    let at = s.pages.collection_location();
                    (Volume::Collection, at, view::page_count(s))
                }
                Screen::Binder => {
                    let at = s.pages.binder_location();
                    (Volume::Gear, at, view::binder_pages(s))
                }
                Screen::Powers => {
                    let at = s.pages.powers_location();
                    (Volume::Powers, at, view::powers_page_count(s))
                }
                _ => return None,
            }
        };
        Some(OpenBook {
            volume,
            at,
            entries,
        })
    }
}
