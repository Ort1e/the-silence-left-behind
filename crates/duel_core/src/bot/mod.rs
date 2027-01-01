//! The bots that play the player's side: a greedy one (`choose`, used by `devtools sim`) and one that looks ahead
//! (`planner/`).
//!
//! The greedy one isn't smart: one action at a time. It plays its main phase first (graveyard effects, summons
//! by the board they leave (`trade.rs`), spells, traps), then attacks only when the attack wins,
//! then ends the turn.
//! That's enough to compare cards and enemies against each other; it isn't a
//! measure of how a good human would do.

mod flip;
mod planner;
mod play;
mod trade;
mod trap;

pub use planner::{Limits, Planner, Weights};
pub use play::{Beat, LONGEST, MAX_STEPS, pick, play_out};

/// Bump after a change of how a bot plays: the fights kept by devtools are then played again.
pub const VERSION: u32 = 6;

use crate::card::{Action, CardId, Cost, Kind, Trigger};
use crate::game::{Game, PlayerAction, Prompt, Target, Who, Window};

/// The DEF the bot expects of a face-down monster: it can't see the real one.
const HIDDEN_DEF: i32 = 1500;

/// Plays the player's side: picks one of the `legal_actions()`.
pub trait Pilot {
    fn choose(&mut self, g: &Game, actions: &[PlayerAction]) -> PlayerAction;
}

/// The greedy bot: `choose`.
pub struct Greedy;

impl Pilot for Greedy {
    fn choose(&mut self, g: &Game, actions: &[PlayerAction]) -> PlayerAction {
        choose(g, actions)
    }
}

/// What an attack on the enemy monster in this zone has to beat.
fn wall(g: &Game, zone: usize) -> i32 {
    match &g.board.enemy.monsters[zone] {
        Some(m) if m.face_down && g.card(m.card).burrow.is_some() => HIDDEN_DEF,
        Some(m) if m.attack_position => g.atk(Who::Enemy, zone),
        _ => g.def(Who::Enemy, zone),
    }
}

/// How good a target is to hit (enemy cards) or to get (own cards).
fn target_value(g: &Game, t: &Option<Target>) -> i32 {
    match *t {
        None => 0,
        Some(Target::OwnMonster(z)) => g.atk(Who::Player, z) / 100,
        Some(Target::EnemyMonster(z)) if g.face_down(Who::Enemy, z) => 12,
        Some(Target::EnemyMonster(z)) => 10 + g.atk(Who::Enemy, z) / 100,
        Some(Target::EnemySpellTrap(z)) => match &g.board.enemy.spell_traps[z] {
            Some(st) if st.face_down => 12,
            Some(_) => 15,
            None => 0,
        },
        Some(Target::EnemyField) => 15,
        Some(Target::Card(c)) => g.card(c).atk / 100,
    }
}

/// How good a deck card is to take: one with a useful graveyard effect when it goes to the
/// graveyard, else what it is worth in the hand.
fn pick_value(g: &Game, c: CardId) -> i32 {
    let to_graveyard = matches!(
        &g.queue.prompt,
        Some(Prompt::Pick {
            action: Action::SendFromDeckToGraveyard(_),
            ..
        })
    );
    if !to_graveyard {
        return trade::worth(g, c) / 100;
    }
    let d = g.card(c);
    let effect = d
        .effects
        .iter()
        .find(|e| e.trigger == Trigger::BanishFromGraveyard);
    let value = match effect.map(|e| &e.action) {
        None => 0,
        Some(Action::DestroyCards { zones, .. }) if trade::enemy_has(g, *zones) => 23,
        Some(Action::DestroyCards { .. }) => 15,
        Some(_) => 20,
    };
    value + d.atk / 100
}

/// A summon's score from its gain in ATK points. One that loses on the trade is never made.
fn summon(base: i32, gain: i32) -> i32 {
    if gain <= 0 { -10 } else { base + gain / 100 }
}

/// An enemy effect you choose: the same rule as a piloted side.
fn choose_value(g: &Game, option: usize) -> i32 {
    match &g.queue.prompt {
        Some(Prompt::Choice { options, .. })
            if g.piloted_choice(Who::Player, options) == option =>
        {
            1
        }
        _ => 0,
    }
}

/// Shuffle back as many as it can, in the pile's order.
fn recycle_value(g: &Game, card: CardId) -> i32 {
    match &g.queue.prompt {
        Some(Prompt::Recycle { options, .. }) => {
            -(options.iter().position(|c| *c == card).unwrap_or(0) as i32)
        }
        _ => 0,
    }
}

/// Whether `a` spends a spell or the power on a recycle that isn't worth it: no bot does.
pub(crate) fn wasted_recycle(g: &Game, a: &PlayerAction) -> bool {
    let effect = match a {
        PlayerAction::ActivateSpell { hand, .. } => {
            let effects = &g.card(g.board.player.hand[*hand]).effects;
            effects.iter().map(|e| &e.action).find(|a| recycles(a))
        }
        PlayerAction::UsePower { .. } => g
            .current_power()
            // A branch that does more than recycle is worth it for the rest.
            .and_then(|pw| match pw.actions.as_slice() {
                [only] if recycles(only) => Some(only),
                _ => None,
            }),
        _ => None,
    };
    effect.is_some_and(|e| !worth_recycling(g, e))
}

fn recycles(a: &Action) -> bool {
    matches!(a, Action::ShuffleBanishedIntoDeck { .. })
}

fn spell_value(g: &Game, card: CardId, target: &Option<Target>) -> i32 {
    let base = if matches!(g.card(card).kind, Kind::Spell | Kind::QuickSpell) {
        30
    } else {
        35
    };
    base + flip::value(g, card, target).unwrap_or_else(|| target_value(g, target))
}

fn attack_value(g: &Game, attacker: usize, target: Option<usize>) -> i32 {
    let atk = g.atk(Who::Player, attacker);
    let toll = g.attack_toll(Who::Enemy);
    match target {
        // Paid before anything else: the attack would lose the fight.
        _ if toll >= g.board.player.life_points => -50,
        None => 25,
        Some(t) => {
            if atk > wall(g, t) {
                20
            } else {
                -50
            }
        }
    }
}

fn score(g: &Game, a: &PlayerAction) -> i32 {
    if wasted_recycle(g, a) {
        return -1;
    }
    // What it wanted to answer has its answer: a second one would be spent for nothing.
    if matches!(g.queue.window, Some(Window::OwnLink { .. })) && *a != PlayerAction::Pass {
        return -1;
    }
    let p = &g.board.player;
    match a {
        PlayerAction::GraveyardEffect { choice, .. } => 50 + target_value(g, choice),
        PlayerAction::NormalSummon {
            hand,
            tributes,
            defense,
        } => {
            // In defense only when the card asks for it: the greedy bot keeps attacking with what it summons.
            let lower = *defense && !g.card(p.hand[*hand]).defense_position;
            summon(45, trade::gain(g, p.hand[*hand], tributes, false)) - i32::from(lower)
        }
        PlayerAction::CortegeSummon { extra, materials } => {
            summon(40, trade::gain(g, p.vestiges[*extra], materials, false))
        }
        PlayerAction::EffigySummon { extra, materials } => {
            summon(40, trade::gain(g, p.vestiges[*extra], materials, true))
        }
        // Use a trigger, unless its life cost would leave too little life: the bot doesn't weigh keeping a card in
        // the deck.
        PlayerAction::ActivateTrigger { index, .. } if trigger_life_left(g, *index) < LOW_LIFE => {
            -1
        }
        PlayerAction::ActivateTrigger { target, .. } => 80 + target_value(g, target),
        PlayerAction::DeclineTrigger => 0,
        PlayerAction::Pick { card } => pick_value(g, *card),
        PlayerAction::Choose { option } => choose_value(g, *option),
        // Pay the other costs as a side that doesn't choose would.
        PlayerAction::PayCost { pick } => i32::from(g.usual_cost_answer() == Some(*pick)),
        PlayerAction::Recycle { card } => recycle_value(g, *card),
        PlayerAction::StopRecycling => -100,
        // The greedy bot summons to attack, never to defend.
        PlayerAction::SummonPosition { defense } => {
            if *defense {
                -100
            } else {
                10
            }
        }
        // Pay a discard cost with the weakest card.
        PlayerAction::DiscardCost { hand } => {
            let d = g.card(p.hand[*hand]);
            -(if d.kind.is_monster() { d.atk / 100 } else { 10 })
        }
        PlayerAction::MonsterEffect { choice, .. } => {
            let base = if g.queue.window.is_some() { 65 } else { 48 };
            base + target_value(g, choice)
        }
        PlayerAction::UsePower { choice } => 52 + target_value(g, choice),
        PlayerAction::ChoosePower { .. } => 0,
        PlayerAction::ActivateSpell { hand, target } => spell_value(g, p.hand[*hand], target),
        PlayerAction::SetCard { .. } => 30,
        PlayerAction::Attack { attacker, target } => attack_value(g, *attacker, *target),
        // Only to attack with what sits in defense and would win; never to defend (the greedy bot attacks).
        PlayerAction::ChangePosition { zone } => match &p.monsters[*zone] {
            Some(m)
                if !m.attack_position && g.board.enemy.monsters.iter().flatten().count() == 0 =>
            {
                22
            }
            _ => -100,
        },
        PlayerAction::Discard { .. } => 1,
        PlayerAction::EndTurn | PlayerAction::Pass => 0,
        // Answer a real threat (`trap.rs`): a trap spent on a harmless one is a trap missing from the next.
        PlayerAction::ActivateSet { zone, choice } => {
            let set = p.spell_traps[*zone].as_ref();
            match set.and_then(|st| flip::value(g, st.card, choice)) {
                Some(worth) => 70 + worth,
                None => trap::score(g, *zone, target_value(g, choice)),
            }
        }
    }
}

/// Picks the highest-scoring legal action.
pub fn choose(g: &Game, actions: &[PlayerAction]) -> PlayerAction {
    actions
        .iter()
        .max_by_key(|a| score(g, a))
        .cloned()
        .unwrap_or(PlayerAction::EndTurn)
}

/// Below this much life left, the bot doesn't pay a trigger's life cost.
const LOW_LIFE: i32 = 2000;

/// A deck this thin (or already drained) is close to fatigue: one card back is worth a turn.
const NEAR_FATIGUE: usize = 3;

/// Whether shuffling banished cards back is worth a card from the hand: with none to take it only wastes the card,
/// with one it only pays near fatigue (it draws for two or more).
fn worth_recycling(g: &Game, a: &Action) -> bool {
    match g.recycle_options(Who::Player, a, &[]).len() {
        0 => false,
        1 => g.board.player.deck.len() <= NEAR_FATIGUE || g.board.player.fatigue > 0,
        _ => true,
    }
}

/// The life the life cost of your waiting trigger `index` would leave (no limit without one).
fn trigger_life_left(g: &Game, index: usize) -> i32 {
    let life = g.board.player.life_points;
    let Some(Prompt::Trigger { waiting }) = &g.queue.prompt else {
        return i32::MAX;
    };
    let w = &waiting[index];
    let mut effects = g.card(w.card).effects.iter();
    let cost = effects.find_map(|e| {
        (e.trigger == w.trigger)
            .then_some(e.cost.as_ref())
            .flatten()
    });
    match cost {
        Some(Cost::Life(n)) => life - g.life_cost(Who::Player, *n),
        _ => i32::MAX,
    }
}
