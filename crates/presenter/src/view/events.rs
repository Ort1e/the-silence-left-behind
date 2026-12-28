//! The events of a fight, as the player may see them.

use crate::cue::{Cue, cue};
use duel_core::game::{LinkMark, Phase, Place, Spot, Zone};
use duel_core::{CardId, GameEvent, Outcome, Who};

/// A `GameEvent` without the cards the player may not know. Each variant is the `GameEvent` of the
/// same name; the engine's doc comments say what they mean.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventView {
    /// `card: None`: a face-down enemy card.
    Moved {
        card: Option<CardId>,
        from: Place,
        to: Place,
        face_down: bool,
    },
    TurnedUp {
        who: Who,
        zone: usize,
        card: CardId,
        attack_position: bool,
    },
    TurnedDown {
        who: Who,
        zone: usize,
        card: CardId,
    },
    PositionChanged {
        who: Who,
        zone: usize,
        attack_position: bool,
    },
    Equipped {
        who: Who,
        spell_trap: usize,
        monster: usize,
    },
    Attack {
        who: Who,
        zone: usize,
        target: Option<usize>,
        attacker: CardId,
        defender: Option<CardId>,
    },
    Strike {
        who: Who,
        zone: usize,
        target: Option<usize>,
    },
    Activated {
        who: Who,
        card: Option<CardId>,
        place: Option<Place>,
    },
    Negated {
        card: CardId,
        by: Option<CardId>,
    },
    Chain {
        links: Vec<LinkMark>,
        resolving: bool,
    },
    LifeChanged {
        who: Who,
        from: i32,
        to: i32,
        paid: bool,
    },
    Fatigue {
        who: Who,
        count: u32,
    },
    Counters {
        who: Who,
        zone: Zone,
        count: u32,
    },
    StatsChanged {
        who: Who,
        zone: usize,
        atk: i32,
        def: i32,
        cannot_attack: bool,
        negated: bool,
    },
    TurnStarted {
        who: Who,
        turn: u32,
    },
    ActBegan {
        who: Who,
        act: u32,
    },
    PhaseStarted {
        who: Who,
        phase: Phase,
    },
    SameSpot {
        who: Who,
    },
    Logged(usize),
    Ended(Outcome),
    /// Nothing the board shows: a shuffle, the power energy, the power chosen.
    Unseen,
}

/// One exhaustive match on `GameEvent`: the variants `EventView` has under the same name and fields, then
/// the other arms.
macro_rules! mirrored {
    ($e:ident; $($same:ident { $($field:ident),+ }),+; $($pattern:pat => $view:expr),+ $(,)?) => {
        match $e {
            $(GameEvent::$same { $($field),+ } => EventView::$same { $($field),+ },)+
            $($pattern => $view,)+
        }
    };
}

impl EventView {
    /// The sound it makes, if it makes one.
    pub fn cue(&self) -> Option<Cue> {
        cue(self)
    }

    pub fn of(e: GameEvent) -> EventView {
        // The events a view shows as they are, then those it changes.
        mirrored!(e;
            TurnedUp { who, zone, card, attack_position },
            TurnedDown { who, zone, card },
            PositionChanged { who, zone, attack_position },
            Equipped { who, spell_trap, monster },
            Attack { who, zone, target, attacker, defender },
            Strike { who, zone, target },
            Activated { who, card, place },
            Negated { card, by },
            Chain { links, resolving },
            LifeChanged { who, from, to, paid },
            Fatigue { who, count },
            Counters { who, zone, count },
            StatsChanged { who, zone, atk, def, cannot_attack, negated },
            TurnStarted { who, turn },
            ActBegan { who, act },
            PhaseStarted { who, phase },
            SameSpot { who };
            GameEvent::Moved { card, from, to, face_down } => moved(card, from, to, face_down),
            GameEvent::Logged(i) => EventView::Logged(i),
            GameEvent::Ended(o) => EventView::Ended(o),
            GameEvent::Shuffled { .. }
            | GameEvent::Energy { .. }
            | GameEvent::PowerChanged { .. } => EventView::Unseen,
        )
    }
}

/// A move, without the card when the player mustn't see it.
fn moved(card: CardId, from: Place, to: Place, face_down: bool) -> EventView {
    let enemy = to.who == Who::Enemy;
    // Set, or a set card taken back unseen. One that reaches a pile is revealed.
    let unseen = matches!((from.spot, to.spot), (Spot::SpellTrap(_), Spot::Outside));
    EventView::Moved {
        card: (!enemy || !(face_down || unseen)).then_some(card),
        from,
        to,
        face_down,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use duel_core::game::{Place, Spot};
    use duel_core::test_support::test_content;

    fn place(who: Who, spot: Spot) -> Place {
        Place { who, spot }
    }

    #[test]
    fn moved_player_card_always_visible() {
        let c = test_content();
        let card = c.cards.id("sexton");
        let from = place(Who::Player, Spot::Hand(0));
        let to = place(Who::Player, Spot::Monster(0));
        let ev = moved(card, from, to, false);
        match ev {
            EventView::Moved { card: c, .. } => assert!(c.is_some()),
            _ => panic!("expected Moved"),
        }
    }

    #[test]
    fn moved_enemy_face_down_card_hidden() {
        let c = test_content();
        let card = c.cards.id("sexton");
        let from = place(Who::Enemy, Spot::Deck);
        let to = place(Who::Enemy, Spot::SpellTrap(0));
        let ev = moved(card, from, to, true);
        match ev {
            EventView::Moved {
                card: c, face_down, ..
            } => {
                assert!(c.is_none(), "face-down enemy card should be hidden");
                assert!(face_down);
            }
            _ => panic!("expected Moved"),
        }
    }

    #[test]
    fn moved_enemy_face_up_card_visible() {
        let c = test_content();
        let card = c.cards.id("sexton");
        let from = place(Who::Enemy, Spot::Deck);
        let to = place(Who::Enemy, Spot::Monster(0));
        let ev = moved(card, from, to, false);
        match ev {
            EventView::Moved { card: c, .. } => assert!(c.is_some()),
            _ => panic!("expected Moved"),
        }
    }

    #[test]
    fn moved_enemy_set_card_taken_back_unseen_hidden() {
        let c = test_content();
        let card = c.cards.id("sexton");
        // From SpellTrap to Outside (taken back face-down)
        let from = place(Who::Enemy, Spot::SpellTrap(0));
        let to = place(Who::Enemy, Spot::Outside);
        let ev = moved(card, from, to, false);
        match ev {
            EventView::Moved { card: c, .. } => {
                assert!(c.is_none(), "unseen set card taken back should be hidden");
            }
            _ => panic!("expected Moved"),
        }
    }

    #[test]
    fn moved_enemy_card_to_pile_revealed() {
        let c = test_content();
        let card = c.cards.id("sexton");
        // From SpellTrap to Graveyard (revealed when reaching a pile)
        let from = place(Who::Enemy, Spot::SpellTrap(0));
        let to = place(Who::Enemy, Spot::Graveyard(0));
        let ev = moved(card, from, to, false);
        match ev {
            EventView::Moved { card: c, .. } => {
                assert!(c.is_some(), "card reaching a pile should be revealed");
            }
            _ => panic!("expected Moved"),
        }
    }

    #[test]
    fn event_view_of_turned_up() {
        let c = test_content();
        let card = c.cards.id("sexton");
        let event = GameEvent::TurnedUp {
            who: Who::Player,
            zone: 0,
            card,
            attack_position: true,
        };
        let view = EventView::of(event);
        assert!(matches!(
            view,
            EventView::TurnedUp {
                who: Who::Player,
                zone: 0,
                ..
            }
        ));
    }

    #[test]
    fn event_view_of_life_changed() {
        let event = GameEvent::LifeChanged {
            who: Who::Player,
            from: 20,
            to: 15,
            paid: false,
        };
        let view = EventView::of(event);
        assert!(matches!(
            view,
            EventView::LifeChanged {
                who: Who::Player,
                from: 20,
                to: 15,
                paid: false,
            }
        ));
    }

    #[test]
    fn event_view_of_shuffled_is_unseen() {
        let event = GameEvent::Shuffled { who: Who::Player };
        let view = EventView::of(event);
        assert!(matches!(view, EventView::Unseen));
    }

    #[test]
    fn event_view_of_ended() {
        let event = GameEvent::Ended(duel_core::Outcome::Won);
        let view = EventView::of(event);
        assert!(matches!(view, EventView::Ended(duel_core::Outcome::Won)));
    }

    #[test]
    fn event_view_of_logged() {
        let event = GameEvent::Logged(42);
        let view = EventView::of(event);
        assert!(matches!(view, EventView::Logged(42)));
    }
}
