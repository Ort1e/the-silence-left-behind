//! The chain: activated effects stacked as links, answered in turn, then resolved last in, first out.
//! The rules: docs/design/game-design.md, "Chain & responses".

use crate::card::{CardId, Trigger};
use crate::game::{Pending, Resolution, Who};

mod answers;
mod links;
mod marks;
mod occasions;
mod resolve;
mod settle;
mod traps;
mod triggers;

/// A chain being built or resolved. Costs and targets are paid and chosen when a link is added.
#[derive(Debug, Clone)]
pub(crate) struct Chain {
    /// What happened just before it, which traps may answer at any link.
    pub(in crate::game) occasions: Vec<Occasion>,
    /// In the order they were added.
    pub(in crate::game) links: Vec<ChainLink>,
    /// It has had two links: their numbers are told until it ends (`marks.rs`).
    pub(in crate::game) numbered: bool,
    /// The triggers that started it and aren't stacked yet.
    pub(in crate::game) waiting: Vec<Pending>,
    pub(in crate::game) stage: Stage,
    /// The side asked for the next answer.
    pub(in crate::game) priority: Who,
    /// Passes in a row: at two, the chain resolves.
    pub(in crate::game) passes: u8,
}

/// Where a chain is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::game) enum Stage {
    /// This side stacks its triggers (the turn player first).
    Stacking(Who),
    /// Both sides answer.
    Open,
    /// Nothing is added any more.
    Resolving,
}

/// One activated effect.
#[derive(Debug, Clone)]
pub(in crate::game) struct ChainLink {
    pub kind: LinkKind,
    /// The trigger of the effects it resolves (a trap: what it answers).
    pub trigger: Trigger,
    pub resolution: Resolution,
    /// What it was added against, if it is an answer aimed at something.
    pub answers: Option<Answered>,
    /// The `serial` of the monster it targets: another one in that zone isn't its target.
    pub aimed: Option<u32>,
    /// A link above negated it: it does nothing.
    pub negated: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::game) enum LinkKind {
    /// The `trigger` effects of its card.
    Effect,
    /// Your power: the actions are in `resolution.rest`.
    Power,
    /// The trap in this zone, turned face up.
    Trap(usize),
    /// `NegateSpellTrap`: negates the link it answers.
    Negation,
    /// The continuous or equip spell placed in this zone: in force once it resolves.
    Placed(usize),
    /// The quick-play spell that was set in this zone, turned face up: it leaves once it resolves.
    SetSpell(usize),
    /// A field spell: placed once it resolves.
    FieldSpell,
}

/// What an answer is aimed at: a link (its index), or one of the chain's occasions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::game) enum Answered {
    Effect(usize),
    Occasion(usize),
}

/// Something that isn't a link but can be answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::game) enum Occasion {
    /// `who`'s monster in `zone` declared an attack (`target: None`: directly).
    Attack {
        who: Who,
        zone: usize,
        target: Option<usize>,
    },
    /// `who` special summoned `card` in `zone` (never a normal summon, a tag-in or a set).
    SpecialSummon { who: Who, card: CardId, zone: usize },
    /// `who`'s monster `card` was destroyed, with this ATK.
    Destroyed { who: Who, card: CardId, atk: i32 },
    /// `who`'s monster destroyed one with this ATK by battle.
    BattleWin { who: Who, atk: i32 },
}

/// A way to answer now: the trigger of the traps that do, the monster they aim at, and what they answer.
#[derive(Debug, Clone, Copy)]
pub(in crate::game) struct Opening {
    pub trigger: Trigger,
    pub target: Option<usize>,
    pub answers: Answered,
}

impl Chain {
    pub(in crate::game) fn new(stage: Stage, priority: Who) -> Self {
        Self {
            occasions: Vec::new(),
            links: Vec::new(),
            numbered: false,
            waiting: Vec::new(),
            stage,
            priority,
            passes: 0,
        }
    }
}

impl ChainLink {
    pub(in crate::game) fn new(kind: LinkKind, trigger: Trigger, resolution: Resolution) -> Self {
        Self {
            kind,
            trigger,
            resolution,
            answers: None,
            aimed: None,
            negated: false,
        }
    }

    pub(in crate::game) fn who(&self) -> Who {
        self.resolution.who
    }
}

#[cfg(test)]
impl super::Game {
    /// `w`'s spells in play: activated, waiting for their link to resolve, not on the field.
    pub(crate) fn in_play(&self, w: Who) -> Vec<CardId> {
        let links = self.queue.chain.iter().flat_map(|c| &c.links);
        let spells = links.filter(|l| {
            l.who() == w
                && l.trigger == Trigger::OnActivate
                && matches!(l.kind, LinkKind::Effect | LinkKind::FieldSpell)
        });
        spells.filter_map(|l| l.resolution.card).collect()
    }

    /// Opens `window` on what it is about, as if it had just happened.
    pub(crate) fn ask_about(&mut self, window: super::Window) {
        use super::Window;
        let who = Who::Enemy;
        let occasion = match window {
            Window::Attack { attacker, target } => {
                let serial = |g: &Self, w: Who, z: usize| {
                    g.side(w).monsters[z].as_ref().map_or(0, |m| m.serial)
                };
                self.attacking = Some((who, attacker));
                self.attack_serials = (
                    serial(self, who, attacker),
                    target.map(|t| serial(self, Who::Player, t)),
                );
                Some(Occasion::Attack {
                    who,
                    zone: attacker,
                    target,
                })
            }
            Window::OpponentSpecialSummoned { card, zone } => {
                Some(Occasion::SpecialSummon { who, card, zone })
            }
            Window::OwnDestroyed { card } => Some(Occasion::Destroyed {
                who: Who::Player,
                card,
                atk: 0,
            }),
            Window::MonsterEffect { .. } | Window::OwnLink { .. } => None,
        };
        let mut chain = Chain::new(Stage::Open, Who::Player);
        chain.occasions.extend(occasion);
        self.queue.chain = Some(chain);
        self.queue.window = Some(window);
    }
}
