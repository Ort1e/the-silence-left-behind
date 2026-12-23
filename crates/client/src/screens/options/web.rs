//! Fullscreen in a browser: the page asks for it, and the browser can end it on its own (Esc, F11, the
//! page's Play button started it). The setting asks; then it follows what the browser did.

use crate::Playing;
use bevy::prelude::*;
use web_sys::{Document, OrientationLockType};

/// Frames to wait for the browser to answer a request; a refused one sets the option back.
const WAIT: u32 = 90;

fn document() -> Option<Document> {
    web_sys::window().and_then(|w| w.document())
}

/// The browser can put the page in fullscreen (an iPhone can't).
pub fn available() -> bool {
    document().is_some_and(|d| d.fullscreen_enabled())
}

fn is_full(d: &Document) -> bool {
    d.fullscreen_element().is_some()
}

/// What the page last asked, and since how many frames it waits for the browser.
#[derive(Default)]
pub(super) struct Asked {
    full: Option<bool>,
    waiting: u32,
}

pub(super) fn follow(
    mut fight: ResMut<Playing>,
    mut seen: Local<Option<bool>>,
    mut asked: Local<Asked>,
) {
    let Some(d) = document() else { return };
    let now = is_full(&d);
    let wanted = fight.session.settings().fullscreen;
    // The browser changed it: the setting follows.
    if *seen != Some(now) {
        *seen = Some(now);
        *asked = Asked {
            full: Some(now),
            waiting: 0,
        };
        if wanted != now {
            fight.session.toggle_fullscreen();
        }
        return;
    }
    if asked.full != Some(wanted) {
        asked.full = Some(wanted);
        asked.waiting = 0;
        // Right after the click: the browser still counts it as the player's gesture.
        if wanted {
            let full = d.document_element().map(|e| e.request_fullscreen());
            if let Some(Ok(())) = full {
                let orientation = web_sys::window().map(|w| w.screen().map(|s| s.orientation()));
                if let Some(Ok(o)) = orientation {
                    // Refused on a computer: nothing to do.
                    let _ = o.lock(OrientationLockType::Landscape);
                }
            }
        } else if now {
            d.exit_fullscreen();
        }
        return;
    }
    // Refused (no gesture, a frame, a setting of the browser): the option says so.
    if wanted && !now {
        asked.waiting += 1;
        if asked.waiting > WAIT {
            asked.full = Some(false);
            fight.session.toggle_fullscreen();
        }
    }
}
