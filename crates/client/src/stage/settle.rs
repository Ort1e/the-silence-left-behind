//! Every event is shown: the board must be what the game says.

use super::{Card, CardView, SideView, Spots, Stage, Table, Who, Zone};

impl<L: Spots> Stage<L> {
    /// Compares with the game (debug builds panic if a card is not where it should be), then takes
    /// what the events don't tell: positions, hints, what can't attack.
    pub fn settle<'a>(&mut self, g: impl Into<Table<'a>>) {
        let g = g.into();
        for who in [Who::Player, Who::Enemy] {
            debug_assert_eq!(
                self.differences(who, &g.side_view(who)),
                Vec::<String>::new()
            );
        }
        self.place(g);
    }

    /// Takes the board as the game has it, with no event to tell how it came there (a demonstration's placed board).
    pub fn place(&mut self, g: Table<'_>) {
        for who in [Who::Player, Who::Enemy] {
            self.snap(who, g.side_view(who));
        }
        self.held.clear();
        // Kept while the card is still at work: a question waits in the middle of its effect.
        if !g.resolving() {
            self.unfeature();
        }
        self.log = g.lines_logged();
        self.outcome = g.outcome();
        self.phase = Some(g.phase());
    }

    fn differences(&self, who: Who, view: &SideView) -> Vec<String> {
        let s = self.side(who);
        let mut out = Vec::new();
        let known = |v: &CardView| (v.card, v.face_down);
        let mut zones = |name: &str, shown: &[Option<Card<L>>], real: &[Option<CardView>]| {
            for (i, (a, b)) in shown.iter().zip(real).enumerate() {
                let (a, b) = (a.as_ref().map(|c| known(&c.view)), b.as_ref().map(known));
                if a != b {
                    out.push(format!("{who:?} {name} {i}: shown {a:?}, is {b:?}"));
                }
            }
        };
        zones("monster", &s.monsters, &view.monsters);
        zones("spell / trap", &s.spell_traps, &view.spell_traps);
        let (field, real) = (&s.field_spell, &view.field_spell);
        zones(
            "field",
            std::slice::from_ref(field),
            std::slice::from_ref(real),
        );
        let hand: Vec<_> = s.hand.iter().map(|c| c.view.card).collect();
        let real: Vec<_> = view.hand.iter().map(|v| v.card).collect();
        if hand != real {
            out.push(format!("{who:?} hand: shown {hand:?}, is {real:?}"));
        }
        for (name, shown, real) in [
            ("deck", s.deck, view.deck),
            ("graveyard", s.graveyard, view.graveyard),
            ("banished", s.banished, view.banished),
            ("extra", s.extra, view.extra),
            ("life", s.life, view.life),
        ] {
            if shown != real {
                out.push(format!("{who:?} {name}: shown {shown}, is {real}"));
            }
        }
        out
    }

    fn snap(&mut self, who: Who, view: SideView) {
        let layout = self.layout;
        let mut next = self.next_id;
        let s = self.side_mut(who);
        let mut put = |slot: &mut Option<Card<L>>, v: Option<CardView>, at: L::Rect| {
            *slot = match (slot.take(), v) {
                (_, None) => None,
                (Some(c), Some(view)) if c.view.card == view.card => Some(Card { view, ..c }),
                (_, Some(view)) => {
                    next += 1;
                    Some(Card {
                        id: next,
                        view,
                        born: at,
                    })
                }
            };
        };
        let n = view.monsters.len();
        let at = layout.zone_rect(who, Zone::Field, n);
        put(&mut s.field_spell, view.field_spell, at);
        for (z, (slot, v)) in s.monsters.iter_mut().zip(view.monsters).enumerate() {
            put(slot, v, layout.zone_rect(who, Zone::Monster(z), n));
        }
        let n = view.spell_traps.len();
        for (z, (slot, v)) in s.spell_traps.iter_mut().zip(view.spell_traps).enumerate() {
            put(slot, v, layout.zone_rect(who, Zone::SpellTrap(z), n));
        }
        let n = view.hand.len();
        let mut hand: Vec<Option<Card<L>>> =
            std::mem::take(&mut s.hand).into_iter().map(Some).collect();
        hand.resize(n, None);
        for (i, (slot, v)) in hand.iter_mut().zip(view.hand).enumerate() {
            put(slot, Some(v), layout.hand_rect(i, n));
        }
        s.hand = hand.into_iter().flatten().collect();
        s.deck = view.deck;
        s.graveyard = view.graveyard;
        s.banished = view.banished;
        s.extra = view.extra;
        s.life = view.life;
        self.next_id = next;
    }
}
