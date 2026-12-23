//! A reward of five cards (a relic or an event adds to the usual three) at the largest text size, in French:
//! the words under one card were once shrunk to the smallest size while its neighbours' kept theirs.

use super::openers::{reward, with};
use super::{opened, settle, test_content, text};
use duel_core::{Lang, RunState};
use presenter::save::TextSize;

#[test]
fn five_offered_cards_keep_their_words_at_the_largest_text_size() {
    let mut app = opened(test_content(), (1568, 882), Lang::Fr);
    with(&mut app, |s| s.set_text_size(TextSize::Larger));
    reward(&mut app);
    with(&mut app, |s| {
        let run = s.flow.run_mut().expect("a run");
        let RunState::Reward(offer) = &run.state else {
            panic!("no reward")
        };
        let five = offer.iter().cycle().take(5).copied().collect();
        run.state = RunState::Reward(five);
    });
    settle(&mut app);
    let small = text::floor(&mut app);
    assert!(small.is_empty(), "\n{}", small.join("\n"));
}
