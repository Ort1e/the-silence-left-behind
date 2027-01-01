//! What the screen shows of a fight: plain data built from a `Game`, so it is testable without a
//! window. A front end draws it.

use crate::text::{CardWord, Hud, Voice};
use duel_core::Rarity;
use duel_core::content::RelicDef;
use duel_core::describe::{Hint, actions_text, capitalize, hint, hint_text, kind_text, race_text};
pub use duel_core::describe::{Keyword, Segment, keyword_text, segments};
use duel_core::game::{Side, Zone};
use duel_core::{CardDef, CardId, Content, Game, Kind, Lang, Registry, Who};

mod binder;
mod card;
mod collection;
mod events;
mod powers;
mod prompt;
mod screens;
mod stats;
pub use prompt::{Asking, ChoiceView, Press, PromptView, ShelfCard, Tone};
pub use screens::*;
mod table;
pub use binder::{BinderPiece, BinderTab, BinderView, Loadout, binder_pages};
pub(crate) use binder::{binder_new, binder_waits};
pub use card::{CardKind, CardView};
pub use collection::{
    CollectionView, Entry, Page, PageCategory, RarityRow, collection, page_count, playable,
};
pub(crate) use collection::{collection_new, collection_waits};
pub use events::EventView;
pub use powers::{PowersView, powers_book, powers_entries, powers_page_count};
pub(crate) use powers::{powers_new, powers_waits};
pub use table::{KnownCard, Table};

/// The order of a deck list: monsters, spells, traps, Vestiges; each by English name.
pub fn deck_key(cards: &Registry, c: CardId) -> (u8, String, CardId) {
    let kind = match CardKind::of(cards.get(c)) {
        CardKind::Spell => 1,
        CardKind::Trap => 2,
        CardKind::Extra => 3,
        CardKind::Monster | CardKind::Hidden => 0,
    };
    (kind, cards.name(c).to_lowercase(), c)
}

/// One side of the board as the player sees it. `C`: a card, as a front end holds it (it may wrap
/// the view with what it needs to draw it).
#[derive(Debug, Clone, PartialEq)]
pub struct SideView<C = CardView> {
    /// Empty for the enemy: its hand is hidden.
    pub hand: Vec<C>,
    pub monsters: Vec<Option<C>>,
    pub spell_traps: Vec<Option<C>>,
    pub field_spell: Option<C>,
    /// Cards on their way from the hand to where they land: empty in a game at rest.
    pub played: Vec<C>,
    /// Signed: a front end that follows the events may count back from the end.
    pub deck: i32,
    pub graveyard: i32,
    pub banished: i32,
    pub extra: i32,
    pub life: i32,
}

impl<C> Default for SideView<C> {
    fn default() -> Self {
        SideView {
            hand: Vec::new(),
            monsters: Vec::new(),
            spell_traps: Vec::new(),
            field_spell: None,
            played: Vec::new(),
            deck: 0,
            graveyard: 0,
            banished: 0,
            extra: 0,
            life: 0,
        }
    }
}

impl SideView {
    pub fn of(g: &Game, who: Who) -> SideView {
        let s: &Side = g.side(who);
        let monsters = s
            .monsters
            .iter()
            .enumerate()
            .map(|(z, m)| {
                m.as_ref().map(|m| {
                    if m.face_down {
                        return CardView::turned_down(g, m.card, who, m.materials.len());
                    }
                    CardView {
                        atk: Some(g.atk(who, z)),
                        def: (g.card(m.card).kind != Kind::Cortege).then(|| g.def(who, z)),
                        attack_position: m.attack_position,
                        materials: m.materials.len(),
                        cannot_attack: m.cannot_attack || m.cannot_attack_next > 0,
                        negated: m.negated,
                        ..CardView::of_side(g, m.card, who)
                    }
                })
            })
            .collect();
        let spell_traps = s
            .spell_traps
            .iter()
            .map(|st| {
                st.as_ref().map(|st| {
                    let d = g.card(st.card);
                    let hint = hint(d);
                    if st.face_down && who == Who::Enemy {
                        CardView::hidden(hint)
                    } else {
                        CardView {
                            face_down: st.face_down,
                            counters: st.counters,
                            hint,
                            ..CardView::of_side(g, st.card, who)
                        }
                    }
                })
            })
            .collect();
        SideView {
            hand: if who == Who::Player {
                s.hand
                    .iter()
                    .map(|&c| CardView::of_side(g, c, who))
                    .collect()
            } else {
                vec![]
            },
            monsters,
            spell_traps,
            field_spell: s.field_spell.as_ref().map(|st| CardView {
                counters: st.counters,
                ..CardView::of_side(g, st.card, who)
            }),
            played: Vec::new(),
            deck: s.deck.len() as i32,
            graveyard: s.graveyard.len() as i32,
            banished: s.banished.len() as i32,
            extra: s.vestiges.len() as i32,
            life: s.life_points,
        }
    }
}

/// The power widget: active power, its text and the energy bar.
pub struct PowerView {
    pub name: String,
    pub text: String,
    pub energy: u32,
    pub max: u32,
    pub cost: u32,
}

impl PowerView {
    pub fn of(g: &Game, voice: Voice) -> Option<PowerView> {
        let p = g.current_power()?;
        Some(PowerView {
            name: voice.power(p),
            text: capitalize(&actions_text(voice.language(), &p.actions)),
            energy: g.player().energy,
            max: g.rules().energy.max,
            cost: g.power_cost(p),
        })
    }
}

/// The line on the enemy's turn: the pool it plays now, or next, and the act of an enemy that loops its pools.
pub fn enemy_turn(g: &Game) -> Hud {
    let ai = &g.enemy_ai();
    let (pool, cycles) = if g.busy() || g.window().is_some() {
        (ai.pool(), ai.cycles())
    } else {
        ai.next_pool()
    };
    Hud::enemy_turn(ai.turns, ai.def.rotation, pool, cycles, ai.pool_turns())
}

/// The damage of the next empty draw, once the deck is nearly empty (the hint the design asks for).
pub fn fatigue_next(g: &Game) -> Option<i32> {
    let p = &g.player();
    (p.deck.len() <= 2).then(|| (p.fatigue as i32 + 1) * g.rules().fatigue_damage)
}

/// True if the zone is the one the last enemy step was about.
pub fn focused(g: &Game, who: Who, zone: Zone) -> bool {
    g.focus() == Some((who, zone))
}

/// A card the player can add to the starter on the setup screen.
#[derive(Debug, Clone)]
pub struct AddCardView {
    pub id: String,
    pub name: String,
    pub line: String,
    pub text: String,
}

/// The archetype's cards outside its starter (no draft, no upgrade): the reward pool.
pub fn reward_cards(c: &Content, archetype: &str) -> Vec<AddCardView> {
    let Some(a) = c.archetype(archetype) else {
        return vec![];
    };
    let source = format!("archetypes/{archetype}");
    let voice = Voice {
        lang: Lang::En,
        content: c,
    };
    let in_starter = |id: &str| {
        a.starter
            .main
            .iter()
            .chain(&a.starter.extra)
            .any(|(x, _)| x == id)
    };
    c.cards_from(&source)
        .into_iter()
        .map(|i| (i, c.cards.get(i)))
        .filter(|(_, d)| d.upgrade_of.is_none() && !d.draft && !in_starter(&d.id))
        .map(|(i, d)| {
            let (line, text) = card_text(voice, d);
            AddCardView {
                id: d.id.clone(),
                name: c.cards.name(i).to_owned(),
                line,
                text,
            }
        })
        .collect()
}

/// The rarity shown with a card: an enemy's card has none.
pub fn rarity(d: &CardDef) -> Option<Rarity> {
    rarity_as(d, d.enemy)
}

/// `rarity` of a card in the enemy's hands (`enemy`: a class card in its pools has none) or the player's.
pub fn rarity_as(d: &CardDef, enemy: bool) -> Option<Rarity> {
    (!enemy).then_some(d.rarity)
}

/// What a face-down card tells, in words.
pub fn hint_words(voice: Voice, hint: &Hint) -> String {
    hint_text(voice.language(), hint)
}

/// Type line and rules text for the detail panel, with what its keywords mean.
pub fn card_text(voice: Voice, d: &CardDef) -> (String, String) {
    card_text_as(voice, d, d.enemy)
}

/// `card_text` as the enemy plays the card (`enemy`) or the player.
pub fn card_text_as(voice: Voice, d: &CardDef, enemy: bool) -> (String, String) {
    let lang = voice.lang;
    let mut line = kind_text(voice.language(), d);
    if let Some(race) = &d.race {
        let more = race_text(voice.language(), race).to_owned();
        line = voice.say(CardWord::TypeLine { line, more });
    }
    if d.level > 0
        && matches!(
            d.kind,
            Kind::Monster | Kind::Accord | Kind::Amalgam | Kind::Effigy
        )
    {
        let more = voice.say(CardWord::Level { n: d.level });
        line = voice.say(CardWord::TypeLine { line, more });
    }
    // A curse says so first: "Curse · Monster · Level 1".
    if d.curse {
        let curse = voice.say(CardWord::Curse);
        line = voice.say(CardWord::TypeLine {
            line: curse,
            more: line,
        });
    }
    (line, voice.content.display_text(lang, d, enemy))
}

/// A relic's text.
pub fn relic_text(voice: Voice, r: &RelicDef) -> String {
    voice.content.relic_text(voice.lang, r)
}

#[cfg(test)]
mod tests;
