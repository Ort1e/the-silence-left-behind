//! What a fight asks the player (`describe/ask.rs`).

use super::*;
use crate::Content;
use crate::card::{Action, Cost, Trigger};
use crate::game::{
    Assault, CostPick, FieldMonster, Pile, PlayerAction, Prompt, Resolution, Waiting, Who, Window,
};
use crate::{CardId, Game, fight};

fn windows(card: CardId) -> Vec<Window> {
    let attack = |target| Window::Attack {
        attacker: 0,
        target,
    };
    let effect = Window::MonsterEffect {
        card,
        trigger: Trigger::OnSummon,
        zone: Some(0),
    };
    every!(Window:
        Window::Attack { .. } => [attack(None), attack(Some(0))],
        Window::MonsterEffect { .. } => [effect],
        Window::OwnDestroyed { .. } => [Window::OwnDestroyed { card }],
        Window::OpponentSpecialSummoned { .. } => [Window::OpponentSpecialSummoned { card, zone: 0 }],
        Window::OwnLink { .. } => [Window::OwnLink { card: Some(card) }],
    )
}

/// `free` has an effect without a cost, `paid` with one.
fn prompts(free: CardId, paid: CardId) -> Vec<Prompt> {
    let waiting = |card, mandatory| Waiting {
        card,
        trigger: Trigger::OnSummon,
        zone: Some(0),
        options: vec![None],
        mandatory,
    };
    let trigger = |card, mandatory| Prompt::Trigger {
        waiting: vec![waiting(card, mandatory)],
    };
    let pick = |card, action| Prompt::Pick {
        action,
        resolution: Resolution::new(Who::Player, card, None, None),
        options: Vec::new(),
    };
    let discard = |count| Prompt::DiscardCost {
        card: free,
        trigger: Trigger::OnSummon,
        zone: None,
        target: None,
        count,
        filter: any(),
        options: Vec::new(),
    };
    let cost = |cost, picked: usize| Prompt::Cost {
        card: free,
        cost,
        action: Box::new(PlayerAction::EndTurn),
        before: None,
        picked: vec![CostPick::Zone(0); picked],
        options: Vec::new(),
    };
    let recycle = |card, picked: usize| Prompt::Recycle {
        action: Action::ShuffleBanishedIntoDeck {
            max: 3,
            filter: any(),
            draw: 0,
            draw_min: 0,
        },
        picked: vec![free; picked],
        resolution: Resolution::new(Who::Player, card, None, None),
        options: Vec::new(),
    };
    every!(Prompt:
        Prompt::Trigger { .. } => [
            trigger(free, true),
            trigger(free, false),
            trigger(paid, false),
            Prompt::Trigger { waiting: vec![waiting(free, false); 2] },
        ],
        Prompt::Pick { .. } => [
            pick(Some(free), Action::SearchDeck(any())),
            pick(Some(free), Action::SendFromDeckToGraveyard(any())),
            pick(Some(free), Action::SpecialSummonFromDeck(any())),
            pick(Some(free), Action::SetFromDeck(any())),
            pick(Some(free), Action::SetFromDeckOrGraveyard(any())),
            pick(Some(free), Action::Draw(1)),
            pick(None, Action::SearchDeck(any())),
        ],
        Prompt::DiscardCost { .. } => [discard(1), discard(2)],
        Prompt::Choice { .. } => [Prompt::Choice {
            options: Vec::new(),
            resolution: Resolution::new(Who::Enemy, Some(free), None, None),
        }],
        Prompt::Cost { .. } => [
            cost(Cost::Banish { count: 1, filter: any() }, 0),
            cost(Cost::Banish { count: 2, filter: any() }, 0),
            cost(Cost::Banish { count: 2, filter: any() }, 1),
            cost(Cost::ShuffleBanished { count: 1, filter: any() }, 0),
            cost(Cost::Tribute { count: 2, filter: any() }, 0),
            cost(Cost::BanishField { count: 1, filter: any() }, 0),
        ],
        Prompt::Recycle { .. } => [recycle(Some(free), 0), recycle(Some(free), 2), recycle(None, 1)],
        Prompt::Redeclare { .. } => [redeclare()],
        Prompt::SummonPosition { .. } => [summon_position(free)],
    )
}

/// The attack to declare again.
fn redeclare() -> Prompt {
    Prompt::Redeclare {
        attack: Assault {
            who: Who::Player,
            zone: 0,
            target: Some(0),
        },
    }
}

/// The battle position of a special summon from the graveyard.
fn summon_position(card: CardId) -> Prompt {
    Prompt::SummonPosition {
        card,
        pile: Pile::Graveyard,
        index: 0,
        resolution: Resolution::new(Who::Player, Some(card), None, None),
    }
}

pub(super) fn add(book: &mut Book) {
    let c = Content::load_default().expect("data/ should load");
    let (free, paid) = (c.cards.id("sexton"), c.cards.id("brass_lament"));
    let mut g = fight(&c, "dirgewrought", "ringborn", 1, Some(true)).expect("a fight");
    g.board.player.monsters[0] = Some(FieldMonster::new(free, true));
    g.board.enemy.monsters[0] = Some(FieldMonster::new(free, true));
    // What it costs is not the data's.
    let mut e = effect("OnSummon", Action::Draw(1));
    g.reg.edit(free).effects = vec![e.clone()];
    e.cost = Some(Cost::Discard {
        count: 1,
        filter: any(),
    });
    g.reg.edit(paid).effects = vec![e];

    let unnamed = |g: &Game, lang, text: Option<String>| {
        let mut text = text.expect("a question");
        for id in [free, paid] {
            text = text.replace(c.card_name(lang, id), "{card}");
        }
        match g.powers.first() {
            Some(p) => text.replace(c.power_name(lang, p), "{power}"),
            None => text,
        }
    };
    for window in windows(free) {
        let name = book.name("Window", &window);
        g.queue.window = Some(window);
        book.add(&name, |l| unnamed(&g, l.lang, g.window_text(&c, l.lang)));
    }
    for prompt in prompts(free, paid) {
        let name = book.name("Prompt", &prompt);
        g.queue.prompt = Some(prompt);
        book.add(&name, |l| unnamed(&g, l.lang, g.prompt_text(&c, l.lang)));
    }
    let no_power = prompts(free, paid).into_iter();
    g.queue.prompt = no_power.into_iter().find(|p| {
        matches!(
            p,
            Prompt::Pick {
                resolution: Resolution { card: None, .. },
                ..
            }
        )
    });
    g.powers.clear();
    book.add("Prompt.no_power", |l| {
        unnamed(&g, l.lang, g.prompt_text(&c, l.lang))
    });
}
