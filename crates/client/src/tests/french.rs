//! Another language: no English word of the program on screen, and no English name of `data/`.

use super::kit::{no_english_name, texts};
use super::{act, app, fight, start, test_content};
use crate::fight::hud::preview_text;
use crate::state::Fight;
use crate::target::{Pile, Target};
use bevy::prelude::*;
use duel_core::Zone;
use duel_core::{Lang, Who};
use presenter::text::Voice;
use std::collections::{BTreeSet, HashSet};

/// Plays until the enemy has a face-down spell or trap, and returns its place.
fn until_hidden(app: &mut App) -> Option<Target> {
    for _ in 0..400 {
        let f = fight(app);
        if f.over() {
            return None;
        }
        let traps = &f.game().expect("a fight").enemy().spell_traps;
        let hidden = traps
            .iter()
            .position(|s| s.as_ref().is_some_and(|s| s.face_down));
        if f.session.bout.busy() {
            fight(app).click(Target::Next);
            app.update();
            continue;
        }
        if let Some(z) = hidden {
            return Some(Target::Field(Who::Enemy, Zone::SpellTrap(z)));
        }
        let chosen = {
            let g = f.game().expect("a fight");
            duel_core::choose(g, &g.legal_actions())
        };
        act(app, &chosen, false, "french");
    }
    None
}

/// A name in English, and whether a text can hold it among other words (a short name is too
/// common a word for that).
pub(in crate::tests) type Name = (String, bool);

/// The names of `data/` in a language, in the same order for every language.
fn names(voice: Voice) -> Vec<Name> {
    let (c, lang) = (voice.content, voice.lang);
    let mut out = Vec::new();
    for (id, d) in c.cards.cards.iter().enumerate() {
        // Drafts aren't translated.
        if !d.draft {
            out.push((voice.card(id), true));
            out.push((voice.short_card(id), false));
        }
    }
    for a in &c.archetypes {
        out.push((voice.archetype(a), true));
        out.extend(a.powers.iter().map(|p| (voice.power(p), false)));
        out.extend(
            a.relics
                .iter()
                .filter(|r| r.implemented())
                .map(|r| (voice.relic(r), true)),
        );
    }
    out.extend(
        c.relics
            .iter()
            .filter(|r| r.implemented())
            .map(|r| (voice.relic(r), true)),
    );
    out.extend(c.enemies.iter().map(|e| (voice.enemy(e), true)));
    let events = c.events.iter();
    out.extend(events.map(|e| (c.event_name(lang, e).to_owned(), true)));
    out
}

/// The names that are the same in English: written here, so that one left in English is seen.
fn same_in(lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::En => &[],
        Lang::Fr => &[
            "Audit",
            "Bise",
            "Cabinet",
            "Catalogue",
            "Chinook",
            "Clause",
            "Finale",
            "Foehn",
            "Harmattan",
            "Interlude",
            "Khamsin",
            "Lot",
            "Page",
            "Reprise",
            "Requiem",
            "Staccato",
            "Zonda",
        ],
    }
}

#[test]
fn every_name_is_translated() {
    let c = test_content();
    for lang in Lang::ALL.into_iter().filter(|l| *l != Lang::En) {
        let of = |lang| names(Voice { lang, content: c });
        let pairs = of(Lang::En).into_iter().zip(of(lang));
        let same = pairs.filter(|(en, to)| en == to).map(|(en, _)| en.0);
        let same: BTreeSet<String> = same.collect();
        let known = same_in(lang).iter().map(|s| s.to_string());
        assert_eq!(same, known.collect(), "the names left in English, {lang:?}");
        assert!(
            c.untranslated(lang).is_empty(),
            "{:?}",
            c.untranslated(lang)
        );
    }
}

/// The English names that aren't a name in `lang` too (Requiem, Clause).
pub(in crate::tests) fn english_only(c: &duel_core::Content, lang: Lang) -> Vec<Name> {
    let of = |lang| names(Voice { lang, content: c });
    let translated: HashSet<String> = of(lang).into_iter().map(|n| n.0).collect();
    let mut english = of(Lang::En);
    english.retain(|(n, _)| !translated.contains(n));
    english
}

#[test]
fn every_enemy_shows_no_english_name() {
    let c = test_content();
    for lang in Lang::ALL {
        for e in &c.enemies {
            let start = start(c, &e.id, 3, true);
            let mut f = Fight::new(c.clone(), start, true).instant();
            while f.session.lang() != lang {
                f.session.switch_language();
            }
            let label = format!("{}, {lang:?}", e.id);
            let mut app = app(f);
            for step in 0.. {
                let f = fight(&mut app);
                if f.over() {
                    break;
                }
                if f.session.bout.busy() {
                    fight(&mut app).click(Target::Next);
                } else {
                    let g = f.game().expect("a fight");
                    let chosen = duel_core::choose(g, &g.legal_actions());
                    act(&mut app, &chosen, false, &label);
                    fight(&mut app).click(Target::Pile(Pile::ALL[step % Pile::ALL.len()]));
                }
                app.update();
                no_english_name(&mut app, &label);
            }
            no_english_name(&mut app, &label);
        }
    }
}

#[test]
fn the_preview_of_a_card_has_no_english_name() {
    let c = test_content();
    for lang in Lang::ALL.into_iter().filter(|l| *l != Lang::En) {
        let english = english_only(c, lang);
        let start = start(c, "ringborn", 1, false);
        let mut f = Fight::new(c.clone(), start, true).instant();
        while f.session.lang() != lang {
            f.session.switch_language();
        }
        for (id, d) in c.cards.cards.iter().enumerate().filter(|(_, d)| !d.draft) {
            let card = preview_text(&f, Target::Look(id)).expect("a card");
            for (name, inside) in &english {
                for t in [&card.name, &card.kind, &card.body] {
                    let wrong = t == name || *inside && t.contains(name);
                    assert!(!wrong, "{}: '{name}' in '{t}'", d.id);
                }
            }
        }
    }
}

#[test]
fn a_french_fight_has_french_cards_and_life() {
    let c = test_content();
    let mut seen = 0;
    for seed in 0..10 {
        let start = start(c, "thornledger", seed, false);
        let mut f = Fight::new(c.clone(), start, true).instant();
        f.session.switch_language();
        let mut app = app(f);
        let Some(hidden) = until_hidden(&mut app) else {
            continue;
        };
        seen += 1;
        app.update();
        let shown = texts(&mut app);
        assert!(shown.iter().any(|t| t.ends_with(" PV")), "{shown:?}");
        assert!(shown.iter().any(|t| t == "Carte face cachée"), "{shown:?}");
        assert!(shown.iter().any(|t| t.starts_with("Réagit ")), "{shown:?}");
        for t in &shown {
            let english = t.contains(" LP") || t.contains("Face-down") || t.contains("Reacts");
            assert!(!english, "{t}");
        }
        let preview = preview_text(&fight(&mut app), hidden).expect("a hidden card");
        assert_eq!(preview.name, "Carte face cachée");
        assert!(preview.body.starts_with("Réagit "), "{}", preview.body);
        let hand = preview_text(&fight(&mut app), Target::Hand(0));
        if let Some(card) = hand {
            assert!(!card.body.contains(" your "), "{}", card.body);
        }
    }
    assert!(seen > 0, "no enemy set a card");
}

#[test]
fn a_switch_redraws_the_cards() {
    let c = test_content();
    let sexton = c.cards.id("sexton");
    let start = start(c, "ringborn", 1, false);
    let mut f = Fight::new(c.clone(), start, true).instant();
    let english = preview_text(&f, Target::Look(sexton)).expect("a card");
    assert!(english.kind.starts_with("Monster · Machine · Level "));
    f.session.switch_language();
    let french = preview_text(&f, Target::Look(sexton)).expect("a card");
    assert!(french.kind.starts_with("Monstre · Machine · Niveau "));
    assert_ne!(english.body, french.body);
    // The faces on screen keep the language they were drawn in, so they are drawn again.
    let mut app = app(f);
    app.update();
    let drawn = |app: &mut App| {
        let w = app.world_mut();
        let mut q = w.query::<&crate::fight::sync::Face>();
        q.iter(w).map(|f| f.1).collect::<Vec<_>>()
    };
    let before = drawn(&mut app);
    assert!(!before.is_empty() && before.iter().all(|l| *l == duel_core::Lang::Fr));
    let mut f = fight(&mut app);
    f.session.switch_language();
    f.touched();
    app.update();
    assert!(drawn(&mut app).iter().all(|l| *l == duel_core::Lang::En));
}
