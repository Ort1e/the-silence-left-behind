//! The fight in progress as a front end reads it: a read-only handle on the `Game`, so a front end
//! never names the engine's types and every question to the rules is asked here.

use super::{CardView, PowerView, SideView, card_text_as, deck_key, enemy_turn, fatigue_next};
use super::{focused, rarity_as};
use crate::icon::Icon;
use crate::intent::{Intent, Pile};
use crate::text::{Hud, Told, Voice};
use crate::view::EventView;
use duel_core::game::{Phase, Window, Zone};
use duel_core::{CardId, Game, Outcome, Rarity, Who};

#[derive(Clone, Copy)]
pub struct Table<'a>(&'a Game);

impl<'a> From<&'a Game> for Table<'a> {
    fn from(g: &'a Game) -> Table<'a> {
        Table(g)
    }
}

/// A card the player may know, as the detail panel reads it.
pub struct KnownCard {
    pub name: String,
    pub kind: String,
    pub body: String,
    pub rarity: Option<Rarity>,
}

impl<'a> Table<'a> {
    /// The cards of a pile, the last one sent first. The deck is sorted: its order is hidden.
    pub fn pile(self, p: Pile) -> Vec<CardId> {
        let g = self.0;
        let cards = match p {
            Pile::Graveyard => &g.player().graveyard,
            Pile::Banished => &g.player().banished,
            Pile::Extra => &g.player().vestiges,
            Pile::Deck => {
                let mut cards = g.player().deck.clone();
                cards.sort_by_key(|&c| deck_key(g.reg(), c));
                return cards;
            }
            Pile::EnemyGraveyard => &g.enemy().graveyard,
            Pile::EnemyBanished => &g.enemy().banished,
        };
        cards.iter().rev().copied().collect()
    }

    pub fn card_view(self, c: CardId) -> CardView {
        CardView::of(self.0, c)
    }

    /// The monster `c` of `who`'s side once turned face-down.
    pub fn turned_down_view(self, c: CardId, who: Who, materials: usize) -> CardView {
        CardView::turned_down(self.0, c, who, materials)
    }

    pub fn side_view(self, who: Who) -> SideView {
        SideView::of(self.0, who)
    }

    /// What an event says.
    pub fn told(self, e: &EventView) -> Option<Told> {
        crate::session::told(self.0, e)
    }

    pub fn icon(self, c: CardId) -> Icon {
        Icon::for_card(self.0.card(c))
    }

    /// A card as `theirs` (on the enemy's side) or the player reads it: an enemy's shows no rarity.
    pub fn known_card(self, voice: Voice, c: CardId, theirs: bool) -> KnownCard {
        let d = self.0.card(c);
        let enemy = d.enemy || theirs;
        let (kind, body) = card_text_as(voice, d, enemy);
        KnownCard {
            name: voice.card(c),
            kind,
            body,
            rarity: rarity_as(d, enemy),
        }
    }

    /// The ATK and DEF of a monster card, as they stand if it is on the field at `at`.
    pub fn stats_line(self, voice: Voice, c: CardId, at: Option<(Who, usize)>) -> Option<String> {
        super::stats::stats_line(voice, self.0, self.0.card(c), at)
    }

    /// What acts on the monster of `who` in `zone`, one line each.
    pub fn effect_lines(self, voice: Voice, who: Who, zone: usize) -> Vec<String> {
        super::stats::effect_lines(voice, self.0, who, zone)
    }

    /// Is an effect still to resolve (a chain under way, or waiting for its answers)?
    pub fn resolving(self) -> bool {
        self.0.resolving()
    }

    pub fn outcome(self) -> Option<Outcome> {
        self.0.outcome()
    }

    pub fn phase(self) -> Phase {
        self.0.phase()
    }

    pub fn lines_logged(self) -> usize {
        self.0.lines_logged()
    }

    pub fn window(self) -> Option<&'a Window> {
        self.0.window()
    }

    /// An effect asks the player something.
    pub fn prompting(self) -> bool {
        self.0.prompt().is_some()
    }

    /// The game asks the player something, or the player can't act.
    pub fn asks(self) -> bool {
        let g = self.0;
        g.window().is_some()
            || g.prompt().is_some()
            || g.choosing_power()
            || g.busy()
            || g.outcome().is_some()
    }

    /// The legal actions as intents.
    pub fn intents(self) -> Vec<Intent> {
        let actions = self.0.legal_actions();
        actions.iter().map(|a| Intent::of(self.0, a)).collect()
    }

    pub fn hand_card(self, i: usize) -> Option<CardId> {
        self.0.player().hand.get(i).copied()
    }

    /// How many zones the row of `zone` has.
    pub fn zones(self, who: Who, zone: Zone) -> usize {
        match zone {
            Zone::Monster(_) | Zone::Field => self.0.side(who).monsters.len(),
            Zone::SpellTrap(_) => self.0.side(who).spell_traps.len(),
        }
    }

    /// True if the zone is the one the last enemy step was about.
    pub fn focused(self, who: Who, zone: Zone) -> bool {
        focused(self.0, who, zone)
    }

    /// The life points of the player and the enemy.
    pub fn life(self) -> [i32; 2] {
        [self.0.player().life_points, self.0.enemy().life_points]
    }

    pub fn enemy_name(self, voice: Voice) -> String {
        voice.enemy(&self.0.enemy_ai().def)
    }

    pub fn boss(self) -> bool {
        self.0.ai(Who::Enemy).def.boss
    }

    /// The name and the number of acts of a boss: one act when it plays no act of its own.
    pub fn entrance(self, voice: Voice) -> Option<(String, String, u32)> {
        let def = &self.0.ai(Who::Enemy).def;
        def.boss.then(|| {
            let acts = def.acts_at_life.len() as u32 + 1;
            (def.id.clone(), voice.enemy(def), acts)
        })
    }

    /// The enemy's id, if it is a boss.
    pub fn boss_id(self) -> Option<&'a str> {
        let def = &self.0.ai(Who::Enemy).def;
        def.boss.then_some(def.id.as_str())
    }

    /// The life totals the boss's acts begin at.
    pub fn act_notches(self) -> Vec<u32> {
        self.0.ai(Who::Enemy).def.acts_at_life.clone()
    }

    pub fn enemy_turn(self) -> Hud {
        enemy_turn(self.0)
    }

    /// The empty draws so far, and the damage of the next one once it is near.
    pub fn fatigue(self) -> (u32, Option<i32>) {
        (self.0.player().fatigue, fatigue_next(self.0))
    }

    pub fn power(self, voice: Voice) -> Option<PowerView> {
        PowerView::of(self.0, voice)
    }
}
