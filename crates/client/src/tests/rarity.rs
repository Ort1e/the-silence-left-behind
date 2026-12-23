//! The rarity of a card, where a card is read.

use super::fight;
use super::kit::texts;
use crate::look::card::Pip;
use crate::look::theme;
use crate::tests::kit::run;
use bevy::prelude::*;
use duel_core::Rarity;
use duel_core::RunState;
use presenter::Screen;

#[test]
fn a_reward_shows_its_rarity_by_color_word_and_pips() {
    let mut app = run(20);
    let mut f = fight(&mut app);
    let card = f.session.content.cards.id("brass_lament");
    let run = f.session.flow.run_mut().expect("a run");
    run.state = RunState::Reward(vec![card]);
    f.session.screen = Screen::Reward;
    f.touched();
    app.update();
    assert!(texts(&mut app).iter().any(|t| t == "Uncommon"));
    let w = app.world_mut();
    let names: Vec<Color> = w
        .query::<(&Text, &TextColor)>()
        .iter(w)
        // A long name may wrap on the card.
        .filter(|(t, _)| t.0.replace('\n', " ") == "Dirgewrought Brass Lament")
        .map(|(_, color)| color.0)
        .collect();
    // Above its text only: the name on the card is baked into its texture by `cardgen` (its ink is tested there).
    let rarity = Some(Rarity::Uncommon);
    assert_eq!(names.len(), 1);
    assert!(names.contains(&theme::rarity_color(rarity)));
    assert_eq!(w.query::<&Pip>().iter(w).count(), 2);
}
