//! What the player has in hand: the clicks made so far (`Selection`), the card they started from, whether its
//! buttons ask first, and the press that moves. `Fight` decides what a click means; this holds the result.

use super::Drag;
use crate::target::Target;
use bevy::math::Vec2;
use presenter::{CardId, Item, Selection, Verb};

/// A place and the card there: another card at the same place is not it.
type Placed = (Target, Option<CardId>);

/// Where the pointer was when a card at work took the panel.
struct Taken {
    /// The card it rested on, which does not take the panel back.
    rest: Option<Target>,
    pointer: Option<Vec2>,
}

#[derive(Default)]
pub struct Picking {
    selection: Option<Selection>,
    /// What the selection started from: only this copy is highlighted.
    held: Option<Target>,
    /// A click took the card: its buttons ask before anything is played.
    asking: bool,
    drag: Option<Drag>,
    /// The card whose panel stays, so that its words can be pointed at.
    pinned: Option<Target>,
    /// The last card pointed at, whose panel stays once the pointer leaves it, and which card it was:
    /// another card at the same place is not it.
    kept: Option<Placed>,
    /// The card at work last frame.
    working: Option<Placed>,
    /// Set while the card that started at work has the panel.
    taken: Option<Taken>,
}

impl Picking {
    pub fn selection(&self) -> Option<&Selection> {
        self.selection.as_ref()
    }

    pub fn held(&self) -> Option<Target> {
        self.held
    }

    pub fn asking(&self) -> bool {
        self.asking
    }

    pub fn pinned(&self) -> Option<Target> {
        self.pinned
    }

    pub(crate) fn pin(&mut self, at: Option<Target>) {
        self.pinned = at;
        if at.is_some() {
            self.taken = None;
        }
    }

    pub fn kept(&self) -> Option<(Target, Option<CardId>)> {
        self.kept
    }

    pub(crate) fn keep(&mut self, at: Target, card: Option<CardId>) {
        self.kept = Some((at, card));
    }

    /// Closes the kept panel.
    pub(crate) fn forget(&mut self) {
        self.kept = None;
        self.taken = None;
    }

    pub(crate) fn taken(&self) -> bool {
        self.taken.is_some()
    }

    /// A card that starts at work takes the panel. The player takes it back by moving the pointer onto
    /// another card (`onto`): a card that slides under a pointer at rest does not.
    pub(crate) fn work(
        &mut self,
        now: Option<Placed>,
        onto: Option<Target>,
        pointer: Option<Vec2>,
    ) {
        if now.is_some() && now != self.working {
            self.taken = Some(Taken {
                rest: onto,
                pointer,
            });
        }
        self.working = now;
        let Some(taken) = &mut self.taken else { return };
        // No position: nothing says the pointer is at rest.
        let moved = pointer.is_none() || pointer != taken.pointer;
        match onto {
            Some(t) if moved && taken.rest != Some(t) => self.taken = None,
            None if moved => taken.rest = None,
            _ => {}
        }
    }

    /// Gives the panel back: something else is over the fight.
    pub(crate) fn release(&mut self) {
        self.taken = None;
    }

    pub fn drag(&self) -> Option<Drag> {
        self.drag
    }

    /// The press is moving a card or an arrow.
    pub fn drag_live(&self) -> bool {
        self.drag.is_some_and(|d| d.live)
    }

    /// The card that follows the pointer. A monster on the field stays: it draws an arrow.
    pub fn dragging(&self) -> Option<Target> {
        self.drag.filter(|d| d.live && d.picked).map(|d| d.from)
    }

    /// `item` as a tribute of a normal summon from hand: its place among the picks, and how many there
    /// are. Nothing for other picks (materials, targets).
    pub(super) fn tribute_order(&self, item: Item) -> Option<(usize, usize)> {
        let s = self.selection.as_ref()?;
        let from_hand = matches!(s.source()?, Item::Hand(_));
        let summon = s
            .verbs()
            .iter()
            .all(|v| matches!(v, Verb::Summon | Verb::SummonDefense | Verb::Set));
        if !from_hand || !summon {
            return None;
        }
        let forced = s.forced_picks();
        let picks = if s.picks().is_empty() {
            &forced[..]
        } else {
            s.picks()
        };
        let at = picks.iter().position(|&p| p == item)?;
        Some((at + 1, s.needed()?))
    }

    /// Would the held card be played: summoned, activated, set, made to attack or turned?
    pub(super) fn plays_a_card(&self) -> bool {
        self.selection.as_ref().is_some_and(|s| {
            s.verbs().iter().any(|v| {
                matches!(
                    v,
                    Verb::Summon | Verb::Activate | Verb::Set | Verb::Attack | Verb::Position
                )
            })
        })
    }

    /// Nothing picked, in the fight the player plays (`None`: none, or watched).
    pub(super) fn reset(&mut self, mine: Option<Selection>) {
        *self = Picking {
            selection: mine,
            // The panel outlives the actions.
            kept: self.kept,
            working: self.working,
            taken: self.taken.take(),
            ..Picking::default()
        };
    }

    /// Lets the held card go.
    pub(super) fn cancel(&mut self) {
        if let Some(s) = &mut self.selection {
            s.cancel();
        }
        self.held = None;
        self.asking = false;
    }

    /// Takes `item`, clicked at `t`, if the clicks so far allow it.
    pub(super) fn take(&mut self, t: Target, item: Item) -> bool {
        let Some(s) = &mut self.selection else {
            return false;
        };
        let first = s.source().is_none();
        let ok = s.pick(item);
        if ok && first {
            self.held = Some(t);
        }
        ok
    }

    pub(super) fn unpick(&mut self, item: Item) {
        if let Some(s) = &mut self.selection {
            s.unpick(item);
        }
    }

    /// The held card waits for a verb, and `t` is another card: starts over.
    pub(super) fn start_over_at(&mut self, t: Target) {
        let Some(s) = &mut self.selection else { return };
        if s.source().is_some() && s.next_picks().is_empty() && self.held != Some(t) {
            s.cancel();
            self.held = None;
        }
    }

    /// The source picked, and what may be done with it.
    pub(super) fn source(&self) -> Option<(Item, Vec<Verb>)> {
        let s = self.selection.as_ref()?;
        Some((s.source()?, s.verbs()))
    }

    /// Picks the verb among the source's. False if it isn't one.
    pub(super) fn choose(&mut self, v: Verb) -> bool {
        self.selection.as_mut().is_some_and(|s| s.choose(v))
    }

    pub(super) fn set_asking(&mut self, asking: bool) {
        self.asking = asking;
    }

    /// Can `item` be picked next?
    pub(super) fn pickable(&self, item: Item) -> bool {
        self.selection
            .as_ref()
            .is_some_and(|s| s.next_picks().contains(&item))
    }

    /// The action the clicks have singled out, if it may be played without asking.
    pub(super) fn settled(&self) -> Option<usize> {
        if self.asking {
            return None;
        }
        let ready = |s: &Selection| s.complete().filter(|_| !s.holds_back());
        self.selection.as_ref().and_then(ready)
    }

    pub(super) fn confirmable(&self) -> Option<usize> {
        self.selection.as_ref().and_then(Selection::confirmable)
    }

    pub(super) fn set_drag(&mut self, drag: Drag) {
        self.drag = Some(drag);
    }

    pub(crate) fn take_drag(&mut self) -> Option<Drag> {
        self.drag.take()
    }

    /// The drag has done its work: the release that follows does nothing more with it.
    pub(super) fn spend_drag(&mut self) {
        self.drag = self.drag.map(|d| Drag { picked: false, ..d });
    }
}
