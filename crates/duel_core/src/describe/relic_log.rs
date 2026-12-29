//! The log's lines about relics and pieces of gear.

use super::log::verb;
use crate::Lang;
use crate::game::{Game, RelicDid, Who};

impl Game {
    pub(super) fn relic_did(&self, who: Who, id: &str, did: &RelicDid) -> String {
        let relic = self.reg.languages.relic_name(Lang::En, id);
        match did {
            RelicDid::Weakens(amount) => format!(
                "{relic}: enemy monsters have {amount} less ATK until the end of the enemy's first turn."
            ),
            RelicDid::Sends { cards, banished } => {
                let names: Vec<&str> = cards.iter().map(|&c| self.card_name(c)).collect();
                let place = if *banished {
                    "are banished"
                } else {
                    "go to the graveyard"
                };
                format!("{relic}: {} {place}.", names.join(" and "))
            }
            RelicDid::Heals { gain, left } => {
                let recover = verb(who, "recover");
                format!("{relic}: {recover} {gain} LP ({left} LP).")
            }
            RelicDid::LessDamage(less) => format!("{relic}: {less} less battle damage."),
            RelicDid::Draws(count) => format!("{relic}: draw {count}."),
            RelicDid::Burns(amount) => format!("{relic}: {amount} damage."),
            RelicDid::Sets(card) => format!("{relic}: {} is set.", self.card_name(*card)),
            RelicDid::LessLife(less) => format!("{relic}: the enemy starts with {less} less LP."),
            RelicDid::Boosts { card, amount } => {
                let n = self.card_name(*card);
                format!("{relic}: {n} gains {amount} ATK this turn.")
            }
            RelicDid::Energizes {
                amount,
                energy,
                max,
            } => format!("{relic}: +{amount} power energy ({energy}/{max})."),
            RelicDid::Saps { card, amount } => {
                format!("{relic}: {} has {amount} less ATK.", self.card_name(*card))
            }
            RelicDid::Negates(card) => format!("{relic}: {} is negated.", self.card_name(*card)),
            RelicDid::NextPool => format!("{relic}: the enemy's next cards come at once."),
            RelicDid::ExtraPlay(n) => {
                format!("{relic}: the enemy plays {n} more spell or trap next turn.")
            }
            RelicDid::Rallies(amount) => {
                format!("{relic}: +{amount} ATK to every monster there this turn.")
            }
            RelicDid::Recovers(cards) => {
                let names: Vec<&str> = cards.iter().map(|&c| self.card_name(c)).collect();
                format!("{relic}: {} back to your hand.", names.join(" and "))
            }
        }
    }
}
