//! The board as shown, without Bevy: it follows the events one by one, so it may be behind the
//! game. Once they are all shown, `settle` compares it with the game. Where things are on screen
//! comes through `Spots` (the client's `layout::Places`).

mod apply;
mod held;
mod settle;
mod spotlight;
mod spots;
#[cfg(test)]
mod tests;
mod timing;

pub use held::passes_through;
pub use spots::Spots;
pub use timing::{ENTRANCE_SECONDS, pace, pause, seconds};

use crate::target::{Pile, Target};
use presenter::LinkMark;
use presenter::text::Told;
use presenter::view::{CardView, EventView, SideView, Table};
use presenter::{Outcome, Who};
use presenter::{Phase, Place, Spot, Zone};

/// A card on screen. Its id stays while it moves.
#[derive(Debug, Clone, PartialEq)]
pub struct Card<L: Spots> {
    pub id: u32,
    pub view: CardView,
    /// Where it was when it appeared.
    pub born: L::Rect,
}

/// Something to see that isn't a card changing place on the board.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect<L: Spots> {
    /// A card that goes to a pile (or between two) and is gone.
    Fly {
        view: CardView,
        from: L::Rect,
        to: L::Rect,
        fade: bool,
    },
    /// The attacker leans towards its target.
    Attack {
        id: u32,
        way: L::Point,
    },
    Strike {
        id: u32,
        way: L::Point,
    },
    Shake {
        id: u32,
    },
    Pulse {
        id: u32,
    },
    Negated {
        id: Option<u32>,
        at: L::Point,
    },
    Life {
        who: Who,
        delta: i32,
    },
    Turn {
        who: Who,
        turn: u32,
    },
    /// A boss's fight opens: its name, and how many acts it plays.
    Entrance {
        id: String,
        name: String,
        acts: u32,
    },
    /// A boss's act `act` begins.
    Act {
        who: Who,
        act: u32,
    },
    /// The enemy's fixed card activates from its usual zone.
    SameSpot {
        who: Who,
    },
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stage<L: Spots> {
    pub player: SideView<Card<L>>,
    pub enemy: SideView<Card<L>>,
    /// Log lines shown (the journal shows no more of a fight).
    pub log: usize,
    /// What the last event shown said; a new turn forgets it.
    pub telling: Option<Told>,
    /// Whose turn is shown.
    pub turn: Option<Who>,
    /// The phase of that turn, as shown.
    pub phase: Option<Phase>,
    pub outcome: Option<Outcome>,
    /// The links of the chain as last told (empty: no numbers to show), and whether the last one is resolving.
    pub chain: Vec<LinkMark>,
    pub resolving: bool,
    /// Where the screen puts the cards: `born` rects and the effects.
    pub spots: L,
    /// Where the last attack and the last activation came from: what a negation is about (a card id alone
    /// can't tell two copies apart).
    attacker: Option<Place>,
    activated: Option<Place>,
    next_id: u32,
    /// Cards on their way to the board, by id: see `held.rs`.
    held: Vec<u32>,
    /// The copy of a card at work on a played spot, by side and id: see `spotlight.rs`.
    copy: Option<(Who, u32)>,
}

impl<L: Spots> Stage<L> {
    /// The fight before `events`, its first ones: an empty field, and piles counted back.
    pub fn opening<'a>(g: impl Into<Table<'a>>, events: &[EventView]) -> Stage<L> {
        let g = g.into();
        let side = |who| {
            let s = g.side_view(who);
            SideView {
                monsters: s.monsters.iter().map(|_| None).collect(),
                spell_traps: s.spell_traps.iter().map(|_| None).collect(),
                deck: s.deck,
                graveyard: s.graveyard,
                banished: s.banished,
                extra: s.extra,
                life: s.life,
                ..SideView::default()
            }
        };
        let mut out = Stage {
            player: side(Who::Player),
            enemy: side(Who::Enemy),
            ..Stage::default()
        };
        for e in events.iter().rev() {
            match e {
                EventView::Moved { from, to, .. } => {
                    out.count(*from, 1);
                    out.count(*to, -1);
                }
                EventView::LifeChanged { who, from, .. } => {
                    out.side_mut(*who).life = *from;
                }
                _ => {}
            }
        }
        out
    }

    pub fn side(&self, who: Who) -> &SideView<Card<L>> {
        match who {
            Who::Player => &self.player,
            Who::Enemy => &self.enemy,
        }
    }

    fn side_mut(&mut self, who: Who) -> &mut SideView<Card<L>> {
        match who {
            Who::Player => &mut self.player,
            Who::Enemy => &mut self.enemy,
        }
    }

    /// Adds to the pile at `p`, if it is one.
    fn count(&mut self, p: Place, by: i32) {
        let s = self.side_mut(p.who);
        let pile = match p.spot {
            Spot::Deck => &mut s.deck,
            Spot::Graveyard(_) => &mut s.graveyard,
            Spot::Banished(_) => &mut s.banished,
            Spot::Extra(_) => &mut s.extra,
            _ => return,
        };
        *pile += by;
    }

    pub fn pile(&self, p: Pile) -> i32 {
        match p {
            Pile::Graveyard => self.player.graveyard,
            Pile::Banished => self.player.banished,
            Pile::Extra => self.player.extra,
            Pile::Deck => self.player.deck,
            Pile::EnemyGraveyard => self.enemy.graveyard,
            Pile::EnemyBanished => self.enemy.banished,
        }
    }

    /// The card shown there.
    pub fn card(&self, t: Target) -> Option<&Card<L>> {
        match t {
            Target::Hand(i) => self.player.hand.get(i),
            Target::Field(w, Zone::Monster(z)) => self.side(w).monsters.get(z)?.as_ref(),
            Target::Field(w, Zone::SpellTrap(z)) => self.side(w).spell_traps.get(z)?.as_ref(),
            Target::Field(w, Zone::Field) => self.side(w).field_spell.as_ref(),
            Target::Played(w, i) => self.side(w).played.get(i),
            _ => None,
        }
    }

    /// Where a place is on screen.
    pub fn rect(&self, p: Place) -> L::Rect {
        let s = self.side(p.who);
        let spots = self.spots;
        let player = p.who == Who::Player;
        let pile = |mine, theirs| spots.pile_rect(if player { mine } else { theirs });
        match p.spot {
            Spot::Graveyard(_) => pile(Pile::Graveyard, Pile::EnemyGraveyard),
            Spot::Banished(_) => pile(Pile::Banished, Pile::EnemyBanished),
            Spot::Deck if player => spots.pile_rect(Pile::Deck),
            Spot::Extra(_) if player => spots.pile_rect(Pile::Extra),
            Spot::Hand(i) if player => spots.hand_rect(i, s.hand.len().max(i + 1)),
            Spot::Monster(i) | Spot::Attached { zone: i, .. } => {
                spots.zone_rect(p.who, Zone::Monster(i), s.monsters.len())
            }
            Spot::SpellTrap(i) => spots.zone_rect(p.who, Zone::SpellTrap(i), s.spell_traps.len()),
            Spot::Field => spots.zone_rect(p.who, Zone::Field, s.monsters.len()),
            Spot::Played => spots.played_rect(p.who),
            Spot::Deck | Spot::Extra(_) | Spot::Hand(_) | Spot::Outside => {
                spots.outside_rect(p.who)
            }
        }
    }
}
