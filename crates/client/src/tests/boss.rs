//! A boss fight announces itself: a title card at the start, and the acts it plays.

use super::{start, test_content};
use crate::layout::Effect;
use crate::motion::effects::EntranceScene;
use crate::motion::effects::Passing;
use crate::state::Fight;
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use duel_core::Lang;
use presenter::Cue;

fn opening(enemy: &str) -> (Vec<Effect>, Vec<Cue>) {
    let c = test_content();
    let mut f = Fight::new(c.clone(), start(c, enemy, 1, false), true);
    let (_, fx, cues) = f.playback.take_effects();
    (fx, cues)
}

#[test]
fn a_boss_with_acts_opens_with_a_title_card() {
    let c = test_content();
    let def = c.enemy("tragedy").expect("the Tragedy");
    let acts = def.acts_at_life.len() as u32 + 1;
    let (fx, cues) = opening("tragedy");
    assert!(
        fx.iter()
            .any(|e| matches!(e, Effect::Entrance { acts: n, .. } if *n == acts)),
        "{fx:?}"
    );
    assert!(
        cues.contains(&Cue::Act),
        "the title card has its sting: {cues:?}"
    );
}

#[test]
fn every_boss_opens_with_a_title_card() {
    let c = test_content();
    for def in c.enemies.iter().filter(|e| e.boss) {
        let (fx, cues) = opening(&def.id);
        let acts = def.acts_at_life.len() as u32 + 1;
        assert!(
            fx.iter()
                .any(|e| matches!(e, Effect::Entrance { acts: n, .. } if *n == acts)),
            "{} has no title card: {fx:?}",
            def.id
        );
        assert!(cues.contains(&Cue::Act), "{}: no sting", def.id);
    }
}

#[test]
fn an_ordinary_enemy_has_no_title_card() {
    let c = test_content();
    let plain = c
        .enemies
        .iter()
        .find(|e| !e.boss)
        .map(|e| e.id.clone())
        .expect("an ordinary enemy");
    let (fx, cues) = opening(&plain);
    assert!(!fx.iter().any(|e| matches!(e, Effect::Entrance { .. })));
    assert!(!cues.contains(&Cue::Act), "no sting either: {cues:?}");
}

#[test]
fn the_title_card_holds_the_opening_events_back() {
    let c = test_content();
    let f = Fight::new(c.clone(), start(c, "tragedy", 1, false), true);
    let pace = crate::stage::pace(f.session.speed, f.playback.stage().turn);
    let wait = f.playback.next_at();
    assert!(
        (wait - f64::from(crate::stage::ENTRANCE_SECONDS) * pace).abs() < 1e-9,
        "the fight should wait for the card: {wait} at pace {pace}"
    );
}

#[test]
fn an_ordinary_enemy_does_not_hold_the_fight_back() {
    let c = test_content();
    let plain = c
        .enemies
        .iter()
        .find(|e| !e.boss)
        .map(|e| e.id.clone())
        .expect("an ordinary enemy");
    let f = Fight::new(c.clone(), start(c, &plain, 1, false), true);
    assert_eq!(f.playback.next_at(), 0.0);
}

#[test]
fn the_act_has_its_own_sound() {
    assert!(Cue::Act > Cue::Attack && Cue::Act < Cue::Damage);
}

fn rect(w: &World, e: Entity) -> Rect {
    Rect::from_center_size(
        w.get::<UiGlobalTransform>(e)
            .expect("transform")
            .translation,
        w.get::<ComputedNode>(e).expect("node").size(),
    )
}

fn assert_banner_fits(w: &World, inner: Entity, text: Entity, context: &str) {
    let room = rect(w, inner);
    let at = rect(w, text);
    let ink = crate::look::shrink::ink(
        w.get::<ComputedNode>(text).expect("node"),
        w.get::<UiGlobalTransform>(text).expect("transform"),
        w.get::<bevy::text::TextLayoutInfo>(text).expect("layout"),
    )
    .expect("glyph ink");
    for bounds in [at, ink] {
        assert!(
            bounds.min.x >= room.min.x - 1.0
                && bounds.min.y >= room.min.y - 1.0
                && bounds.max.x <= room.max.x + 1.0
                && bounds.max.y <= room.max.y + 1.0,
            "{context}: {bounds:?} outside {room:?}"
        );
    }
    for sibling in w.get::<Children>(inner).expect("banner contents").iter() {
        if sibling != text {
            let overlap = at.intersect(rect(w, sibling));
            assert!(
                overlap.width() <= 1.0 || overlap.height() <= 1.0,
                "{context}: text and icon overlap at {overlap:?}"
            );
        }
    }
}

#[test]
fn boss_banner_text_stays_inside_its_content() {
    let c = test_content();
    for window in [(1920, 1080), (844, 390)] {
        for lang in [Lang::En, Lang::Fr] {
            for enemy in ["tragedy", "verdant_verdict"] {
                let mut f = Fight::new(c.clone(), start(c, enemy, 1, false), true);
                while f.session.lang() != lang {
                    f.session.switch_language();
                }
                let (mut app, _) = super::pad::laid_out_in(f, window);
                for _ in 0..2 {
                    app.update();
                }
                let (inner, text) = {
                    let w = app.world_mut();
                    let banners: Vec<Entity> = {
                        let mut q =
                            w.query_filtered::<Entity, (With<Passing>, Without<EntranceScene>)>();
                        q.iter(w).collect()
                    };
                    assert_eq!(banners.len(), 1, "{window:?} {lang:?} {enemy}");
                    let banner = banners[0];
                    let inner = w.get::<Children>(banner).expect("banner child")[0];
                    let texts: Vec<Entity> = {
                        let mut q = w.query_filtered::<Entity, With<Text>>();
                        q.iter(w)
                            .filter(|&e| {
                                std::iter::successors(Some(e), |&e| {
                                    w.get::<ChildOf>(e).map(ChildOf::parent)
                                })
                                .any(|a| a == banner)
                            })
                            .collect()
                    };
                    assert_eq!(texts.len(), 1, "{window:?} {lang:?} {enemy}");
                    (inner, texts[0])
                };
                for size in [38.0, 47.5, 57.0] {
                    app.world_mut()
                        .get_mut::<TextFont>(text)
                        .expect("banner font")
                        .font_size = FontSize::Px(size);
                    app.update();
                    assert_banner_fits(
                        app.world(),
                        inner,
                        text,
                        &format!("{window:?} {lang:?} {enemy} at {size}px"),
                    );
                }
            }
        }
    }
}
