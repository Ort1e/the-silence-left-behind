//! The help screen: the sections, and the one picked, whole.

use crate::Session;
use crate::text::{Guide, Menu};
use duel_core::CardId;

/// A line of a section, and the cards it names.
pub struct GuideLine {
    pub text: String,
    pub cards: Vec<(CardId, String)>,
    /// Its place in the section, if a scenario can be shown for it.
    pub show: Option<usize>,
}

pub struct GuidePage {
    pub title: String,
    pub intro: String,
    pub lines: Vec<GuideLine>,
}

pub struct GuideView {
    pub title: String,
    /// The sections' titles.
    pub sections: Vec<String>,
    pub page: Option<GuidePage>,
    pub show_me: String,
    /// The entry that replays the tutorial.
    pub tutorial: String,
}

impl GuideView {
    pub fn of(s: &Session) -> GuideView {
        let card = |c: CardId| (c, s.content.card_name(s.lang(), c).to_owned());
        let page = s.guide_shown().map(|section| {
            let line = |(i, l): (usize, &duel_core::content::HelpLine)| GuideLine {
                text: l.text.clone(),
                cards: l.cards.iter().map(|&c| card(c)).collect(),
                show: s.can_show(&l.rule).then_some(i),
            };
            GuidePage {
                title: section.title.clone(),
                intro: section.intro.clone(),
                lines: section.lines.iter().enumerate().map(line).collect(),
            }
        });
        let sections = s.content.help_sections(s.lang());
        GuideView {
            title: s.say(Guide::Title),
            sections: sections.into_iter().map(|x| x.title).collect(),
            page,
            show_me: s.say(Guide::ShowMe),
            tutorial: s.say(Menu::Tutorial),
        }
    }
}
