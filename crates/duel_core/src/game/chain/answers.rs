//! Priority: who is asked for the next link, what you can answer with, passing.

use super::{Opening, Stage};
use crate::card::{Action, CardId, Filter, Trigger};
use crate::game::{Game, PlayerAction, Source, Target, Who, Window};

/// A direct attack is worth answering when it takes at least 1/`BIG_HIT_SHARE` of your life points now.
const BIG_HIT_SHARE: i32 = 4;

impl Game {
    /// Asks the side with priority for one more link. Two passes in a row: the chain resolves.
    pub(super) fn ask_next(&mut self) {
        let Some(chain) = &mut self.queue.chain else {
            return;
        };
        if chain.passes >= 2 {
            chain.stage = Stage::Resolving;
            return;
        }
        let w = chain.priority;
        if self.piloted(w) {
            if !self.pilot_answers(w) {
                self.pass_priority();
            }
        } else if self.has_responses() {
            self.queue.window = self.asked_about();
        } else {
            // Auto-pass: you are asked only when you have something to answer with.
            self.pass_priority();
        }
    }

    /// The side with priority adds nothing: the other one is asked.
    pub(in crate::game) fn pass_priority(&mut self) {
        self.queue.window = None;
        if let Some(chain) = &mut self.queue.chain {
            chain.passes += 1;
            chain.priority = chain.priority.other();
        }
    }

    /// What you can add to the chain now, `Pass` last.
    pub(in crate::game) fn responses(&self) -> Vec<PlayerAction> {
        let mut out: Vec<PlayerAction> = (0..self.rules.zones)
            .filter_map(|zone| Some((zone, self.trap_opening(Who::Player, zone)?)))
            .flat_map(|(zone, o)| {
                self.trap_choices(zone, o.trigger)
                    .into_iter()
                    .map(move |choice| PlayerAction::ActivateSet { zone, choice })
            })
            .collect();
        if self.quick_opening(Who::Player) {
            if let Some((_, f)) = self.quick_graveyard() {
                out.extend(self.graveyard_actions(Some(&f)));
            }
            out.extend(self.monster_effect_actions(true));
            out.extend(self.quick_plays());
        }
        out.push(PlayerAction::Pass);
        out
    }

    fn has_responses(&self) -> bool {
        self.responses().len() > 1
    }

    /// What `w`'s set trap in `zone` would answer now, if anything.
    pub(in crate::game) fn trap_opening(&self, w: Who, zone: usize) -> Option<Opening> {
        let mut openings = self.openings(w).into_iter();
        openings.find(|o| self.trap_usable(w, zone, o.trigger, o.target))
    }

    /// The trigger your set trap in `zone` would answer with now, if any.
    pub(crate) fn trap_answers(&self, zone: usize) -> Option<Trigger> {
        self.trap_opening(Who::Player, zone).map(|o| o.trigger)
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
            .find(|e| e.trigger == trigger && picks_its_card(&e.action));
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

    /// Unfinished Spire-like cards: while face-up, once per turn, during the enemy's turn, you can use the
    /// graveyard effect of a matching card. Returns that card and the filter.
    pub(in crate::game) fn quick_graveyard(&self) -> Option<(CardId, Filter)> {
        if !self.enemy_ai.active {
            return None;
        }
        self.active_effects(Who::Player)
            .find_map(|(src, e)| match (src, &e.action) {
                (Source::Spell(st), Action::QuickGraveyardEffects(f))
                    if !self.limit_reached(Who::Player, st.card, |x| {
                        matches!(x.action, Action::QuickGraveyardEffects(_))
                    }) =>
                {
                    Some((st.card, f.clone()))
                }
                _ => None,
            })
    }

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
            Window::OwnDestroyed { .. } | Window::OwnLink { .. } => None,
        };
        let card = zone.and_then(|z| self.board.enemy.monsters[z].as_ref().map(|m| m.card));
        let aims_at_it = |t: &Option<Target>| match t {
            Some(Target::EnemyMonster(z)) => zone == Some(*z),
            Some(Target::Card(c)) => card == Some(*c),
            _ => false,
        };
        let answers = self.responses().iter().any(|a| match a {
            PlayerAction::ActivateSet { .. } => !matches!(w, Window::OwnLink { .. }),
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
}

/// The trap actions whose card the player picks (the enemy's aim by themselves).
fn picks_its_card(a: &Action) -> bool {
    matches!(a, Action::DestroyCards { .. } | Action::ReturnToHand { .. })
}
