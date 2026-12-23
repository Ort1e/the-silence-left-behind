//! The fight on screen without Bevy: the session, the clicks made so far and what is open. Every
//! input rule is here; the Bevy systems only translate pointer events and keys.

mod challenge;
mod click;
mod deck;
mod drop;
pub mod focus;
pub mod help;
mod menu;
mod overlay;
mod phone;
mod picking;
mod play;
mod playback;
mod question;
mod revision;
mod screens;
mod shown;
#[cfg(test)]
mod tests;
mod watch;

pub use overlay::Covering;
pub use picking::Picking;
#[cfg(test)]
pub(crate) use play::Step;
pub use playback::Playback;
pub use question::{Prompt, Tone};
pub use revision::Revision;
pub(crate) use screens::{Act, when};
pub use screens::{has_fullscreen, play_quits};
pub use shown::{Choice, ShelfCard};
pub use watch::Replay;

use crate::layout::Layout;
use crate::target::Target;
use presenter::nav::Navigation;
use presenter::{CardId, Content, Setup};
use presenter::{Intent, Selection, Session};

/// The fight to start.
#[derive(Debug, Clone)]
pub struct Start {
    pub seed: u64,
    pub archetype: Option<String>,
    pub enemy: Option<String>,
    pub setup: Setup,
}

/// Design pixels under which a drag is a click with a shaky hand.
pub const DRAG_START: f32 = 12.0;

/// A press that moves. Nothing happens until it is `live`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drag {
    pub from: Target,
    pub live: bool,
    /// The drag picked its source: without it the card moves nothing.
    pub picked: bool,
}

pub struct Fight {
    pub session: Session,
    /// The clicks made so far.
    pub picking: Picking,
    /// The events being shown, and the board they got to.
    pub playback: Playback,
    /// What is open over the screen: the deck, the journal, the run menu, a pile…
    pub nav: Navigation,
    /// The long-press hint, shown once at the first touch (`help.rs`).
    pub touch_hint: bool,
    /// The controls while Mirror Bot is watched (`watch.rs`).
    pub replay: Replay,
    pub end_dismissed: bool,
    /// `--mute`: silent this session, whatever the saved setting.
    silent: bool,
    /// The game must close.
    pub quit: bool,
    /// Life left by the dev button, before its limits.
    /// Life points at the start of the fight (player, enemy): the full bars.
    pub full_life: [i32; 2],
    /// Chosen by the window's size (`layout/`).
    pub layout: Layout,
    /// A finger has touched the screen: what only a keyboard does gets a button.
    pub fingers: bool,
    /// A controller has been used: the same goes for it.
    pub controller: bool,
    /// Bumped at each change: the screen redraws when it did.
    rev: Revision,
}

impl Fight {
    pub fn new(content: Content, start: Start, muted: bool) -> Fight {
        let Start {
            seed,
            archetype,
            enemy,
            setup,
        } = start;
        Fight::of(
            Session::start(content, seed, archetype, enemy, setup),
            muted,
        )
    }

    /// Nothing chosen yet: the start menu.
    pub fn open(content: Content, muted: bool) -> Fight {
        Fight::of(Session::new(content, None), muted)
    }

    fn of(session: Session, muted: bool) -> Fight {
        // No clock, no thread in a test: the seeds count, the bot moves when asked.
        #[cfg(test)]
        let session = {
            let mut session = session;
            session.set_steady();
            session
        };
        let mut f = Fight {
            session,
            picking: Picking::default(),
            playback: Playback::default(),
            nav: Navigation::default(),
            touch_hint: false,
            replay: Replay::default(),
            end_dismissed: false,
            silent: muted,
            quit: false,
            full_life: [0, 0],
            layout: Layout::default(),
            fingers: false,
            controller: false,
            rev: Revision::default(),
        };
        f.opened();
        f
    }

    /// A new fight is on screen: nothing open over it.
    pub(crate) fn opened(&mut self) {
        self.nav.clear();
        self.end_dismissed = false;
        if let Some(g) = self.session.bout.table() {
            self.full_life = g.life();
        }
        if self.session.demoing() {
            self.open_placed();
        } else {
            self.open_stage();
        }
        self.refresh();
    }

    /// The actions changed: the clicks made so far mean nothing anymore.
    fn refresh(&mut self) {
        // Watched, there is nothing for the player to choose.
        let mine = self
            .session
            .bout
            .game()
            .filter(|_| !self.session.mirror.watching())
            .map(Selection::new);
        self.picking.reset(mine);
        self.touched();
    }

    /// Something shown changed: the screen redraws.
    pub fn touched(&mut self) {
        self.rev.bump();
    }

    /// Differs after each change.
    pub fn revision(&self) -> Revision {
        self.rev
    }

    /// Nothing is heard: `--mute`, or the saved setting.
    pub fn muted(&self) -> bool {
        self.silent || self.session.settings().muted
    }

    /// What the music is multiplied by: its own level, 0 when muted.
    pub fn music_loudness(&self) -> f32 {
        if self.muted() {
            0.0
        } else {
            self.session.settings().music_loudness()
        }
    }

    /// What the sounds are multiplied by, 0 when muted.
    pub fn loudness(&self) -> f32 {
        if self.muted() {
            0.0
        } else {
            self.session.settings().loudness()
        }
    }

    /// The M key and the Sound button: `--mute` is lifted too.
    pub fn toggle_mute(&mut self) {
        let was = self.muted();
        self.silent = false;
        if was == self.session.settings().muted {
            self.session.toggle_mute();
        }
        self.touched();
    }

    pub fn over(&self) -> bool {
        self.session
            .bout
            .table()
            .is_none_or(|g| g.outcome().is_some())
    }

    /// The card the pointer is on, if the player may know it.
    pub fn card_at(&self, t: Target) -> Option<CardId> {
        match t {
            Target::Card(i) => i.card(),
            Target::Look(c) => Some(c),
            Target::Respond(i) => self.card_of(i),
            _ => self.playback.stage().card(t)?.view.card,
        }
    }

    /// The legal actions as intents.
    fn intents(&self) -> Vec<Intent> {
        let g = self.session.bout.table();
        g.map_or(vec![], |g| g.intents())
    }
}
