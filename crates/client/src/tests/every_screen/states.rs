//! The fight states no case opens: the longest words the buttons and the question bar have to hold.

use super::fight;
use super::openers::CASES;
use super::{checks, opened, restarted, settle, text};
use crate::fight::prompt::spawn_bar;
use crate::state::{Prompt, Tone};
use crate::target::Target;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use duel_core::{Content, Lang};

fn look(app: &mut App, bad: &mut Vec<String>) {
    bad.extend(text::cut(app));
    bad.extend(text::crossing(app));
}

/// A fight's HUD in this window and language, then changed and checked: all faults at once.
pub(super) fn all(c: &Content, px: (u32, u32), lang: Lang) -> Vec<String> {
    let case = CASES.iter().find(|k| k.name == "fight").expect("the case");
    let mut app = opened(c, px, lang);
    restarted(&mut app, c, lang);
    (case.before)(&mut app);
    (case.open)(&mut app);
    let mut bad = buttons(&mut app);
    bad.extend(question(c, &mut app, lang));
    bad.into_iter().map(|f| format!("states: {f}")).collect()
}

/// The side buttons' labels change their width, so the lines they take.
fn buttons(app: &mut App) -> Vec<String> {
    let mut bad = Vec::new();
    for _ in 0..3 {
        for _ in 0..3 {
            settle(app);
            bad.extend(checks::phases_clear(app));
            look(app, &mut bad);
            fight(app).click(Target::Answers);
        }
        fight(app).click(Target::Speed);
    }
    bad
}

/// The longest questions, with their buttons.
fn question(c: &Content, app: &mut App, lang: Lang) -> Vec<String> {
    let mut bad = Vec::new();
    let longest = (0..c.cards.cards.len())
        .map(|i| c.card_name(lang, i))
        .max_by_key(|n| n.chars().count())
        .expect("a card");
    let (text, yes, no) = match lang {
        Lang::Fr => (
            "arrive sur le terrain : utiliser son effet (payer 2000 PV) ?",
            "L'utiliser",
            "Ne pas utiliser l'effet",
        ),
        _ => (
            "was summoned: use its effect (pay 2000 Life Points)?",
            "Use it",
            "Skip the effect",
        ),
    };
    for tone in [Tone::Choose, Tone::Answer] {
        let p = Prompt {
            text: format!("{longest} {text}"),
            detail: String::new(),
            error: false,
            tone,
            buttons: vec![
                (yes.to_owned(), Target::Confirm),
                (no.to_owned(), Target::Cancel),
            ],
        };
        let layout = fight(app).layout;
        app.world_mut()
            .run_system_once(move |mut commands: Commands| spawn_bar(&mut commands, layout, &p))
            .expect("spawned");
        super::calm(app);
        bad.extend(text::cut(app));
    }
    bad
}
