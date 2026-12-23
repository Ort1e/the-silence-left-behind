//! The response windows: what you can answer, passing, windows that no longer make sense.

use crate::card::{Action, CardId, Filter, Trigger};
use crate::game::LogEntry;
use crate::game::{Assault, Game, PlayerAction, Source, Target, Who, Window};

/// A direct attack is worth answering when it takes at least 1/`BIG_HIT_SHARE` of your life points now.
const BIG_HIT_SHARE: i32 = 4;

impl Game {
    /// The open window is worth stopping for ("Worth it" answers): a set trap answers its very event; a Quick or
    /// graveyard effect can aim at the card it is about (the attacker, the summoned monster, the monster whose
    /// effect resolves); or the attack would destroy your monster, or hits you directly for a large share of your
    /// life (`BIG_HIT_SHARE`). Read-only and cheap: the window's own answer list, no search. False with no window.
    pub fn worth_answering(&self) -> bool {
        let Some(w) = &self.queue.window else {
            return false;
        };
        let zone = match *w {
            Window::Attack { attacker, .. } => Some(attacker),
            Window::MonsterEffect { zone, .. } => zone,
            Window::OpponentSpecialSummoned { zone, .. } => Some(zone),
            Window::OwnDestroyed { .. } => None,
        };
        let card = zone.and_then(|z| self.board.enemy.monsters[z].as_ref().map(|m| m.card));
        let aims_at_it = |t: &Option<Target>| match t {
            Some(Target::EnemyMonster(z)) => zone == Some(*z),
            Some(Target::Card(c)) => card == Some(*c),
            _ => false,
        };
        let answers = self.responses(w).iter().any(|a| match a {
            PlayerAction::ActivateTrap { .. } => true,
            PlayerAction::MonsterEffect { choice, .. }
            | PlayerAction::GraveyardEffect { choice, .. } => aims_at_it(choice),
            _ => false,
        });
        answers || self.costly_attack(w)
    }

    /// The window's attack would destroy your monster, or hits you directly for a large share of your life.
    fn costly_attack(&self, w: &Window) -> bool {
        let Window::Attack { attacker, target } = *w else {
            return false;
        };
        let a = self.atk(Who::Enemy, attacker);
        let Some(t) = target else {
            return a.saturating_mul(BIG_HIT_SHARE) >= self.board.player.life_points;
        };
        let Some(m) = &self.board.player.monsters[t] else {
            return false;
        };
        // An even fight in attack position destroys both.
        if m.attack_position {
            a >= self.atk(Who::Player, t)
        } else {
            a > self.def(Who::Player, t)
        }
    }

    /// Unfinished Spire-like cards: while face-up, once per turn, during the enemy's turn, you can use the
    /// graveyard effect of a matching card. Returns that card and the filter.
    pub(in crate::game) fn quick_graveyard(&self) -> Option<(CardId, Filter)> {
        if !self.enemy_ai.active {
            return None;
        }
        let used = &self.board.player.used_once_per_turn;
        self.active_effects(Who::Player)
            .find_map(|(src, e)| match (src, &e.action) {
                (Source::Spell(st), Action::QuickGraveyardEffects(f))
                    if !used.contains(&st.card) =>
                {
                    Some((st.card, f.clone()))
                }
                _ => None,
            })
    }

    /// What the player can do in a response window, `Pass` last.
    pub(in crate::game) fn responses(&self, w: &Window) -> Vec<PlayerAction> {
        let (trigger, target) = w.trigger();
        let mut out: Vec<PlayerAction> = (0..self.rules.zones)
            .filter(|&s| self.trap_usable(Who::Player, s, trigger, target))
            .flat_map(|zone| {
                self.trap_choices(zone, trigger)
                    .into_iter()
                    .map(move |choice| PlayerAction::ActivateTrap { zone, choice })
            })
            .collect();
        if let Some((_, f)) = self.quick_graveyard() {
            out.extend(self.graveyard_actions(Some(&f)));
        }
        out.extend(self.monster_effect_actions(true));
        out.push(PlayerAction::Pass);

        out
    }

    /// The targets your set trap in `zone` can aim at for `trigger`: one per card its effect can pick, else `[None]`.
    fn trap_choices(&self, zone: usize, trigger: Trigger) -> Vec<Option<Target>> {
        let Some(st) = &self.board.player.spell_traps[zone] else {
            return vec![];
        };
        let effect = self
            .card(st.card)
            .effects
            .iter()
            .find(|e| e.trigger == trigger && self.picks_its_card(&e.action));
        match effect {
            Some(e) => {
                let options =
                    self.activation_options(Who::Player, &[&e.action], e.cost.as_ref(), None);
                // With nothing to aim at, the trap's other effects (a negation) still work.
                if options.is_empty() {
                    vec![None]
                } else {
                    options
                }
            }
            None => vec![None],
        }
    }

    /// The trap actions whose card the player picks (the enemy's aim by themselves).
    pub(in crate::game) fn picks_its_card(&self, a: &Action) -> bool {
        matches!(a, Action::DestroyCards { .. } | Action::ReturnToHand { .. })
    }

    /// One of your monsters was destroyed: the window opens if a set trap of yours answers it (none is open already).
    pub(in crate::game) fn open_destroyed_window(&mut self, card: CardId) {
        let w = Window::OwnDestroyed { card };
        let (trigger, target) = w.trigger();
        let answers =
            (0..self.rules.zones).any(|s| self.trap_usable(Who::Player, s, trigger, target));
        if self.queue.window.is_none() && self.outcome.is_none() && answers {
            self.queue.window = Some(w);
        }
    }

    /// The enemy special summoned `card` in `zone`: the window opens if you can answer it (a set trap, a Quick
    /// effect), and none is open already.
    pub(in crate::game) fn open_special_summon_window(&mut self, card: CardId, zone: usize) {
        let w = Window::OpponentSpecialSummoned { card, zone };
        if self.queue.window.is_none() && self.outcome.is_none() && self.has_responses(&w) {
            self.queue.window = Some(w);
        }
    }

    /// Auto-pass: a window opens only when the player has something to answer with.
    pub(in crate::game) fn has_responses(&self, w: &Window) -> bool {
        self.responses(w).len() > 1
    }

    /// Closes the open window with no (more) response: the attack or effect goes on.
    pub(in crate::game) fn pass_window(&mut self) {
        match self.queue.window.take() {
            Some(Window::Attack { attacker, target }) => {
                let attack = Assault {
                    who: Who::Enemy,
                    zone: attacker,
                    target,
                };
                self.resolve_battle(attack, false, false);
            }
            Some(Window::MonsterEffect {
                card,
                trigger,
                zone,
            }) => self.resolve_pool_effect(Who::Enemy, card, trigger, zone),
            // Nothing waits on them: the destruction or the summon has happened.
            Some(Window::OwnDestroyed { .. } | Window::OpponentSpecialSummoned { .. }) | None => {}
        }
    }

    /// A response removed what the window was about (Maestro of Dust destroyed the attacker):
    /// the attack or effect doesn't happen.
    pub(in crate::game) fn close_stale_window(&mut self) {
        let stale = match &self.queue.window {
            Some(Window::Attack { attacker, target }) => {
                self.attack_changed(Who::Enemy, *attacker, *target)
            }
            // A spell is outside the field: nothing of it can leave.
            Some(Window::MonsterEffect {
                trigger: Trigger::OnActivate,
                ..
            }) => false,
            Some(Window::MonsterEffect { card, zone, .. }) => {
                !self.still_at(Who::Enemy, *card, *zone)
            }
            Some(Window::OpponentSpecialSummoned { card, zone }) => {
                !self.still_at(Who::Enemy, *card, Some(*zone))
            }
            Some(Window::OwnDestroyed { .. }) | None => false,
        };
        if stale {
            self.queue.window = None;
            self.note(LogEntry::NoLongerHappens);
        }
    }
}
