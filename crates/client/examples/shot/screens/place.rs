//! A run put at a stop, without playing to it.

use duel_core::run::{EventState, RestStep, RunState, Shelf, ShopStock};
use presenter::{Screen, Session};

/// Moves the run to the stop `mode` names, without playing to it.
pub(super) fn put_stop(s: &mut Session, mode: &str, named: Option<&str>) {
    if let Some(mut run) = s.flow.run().cloned() {
        let cards = s.content.cards.cards.iter().enumerate();
        let pool = RunState::Reward(
            cards
                .filter(|(_, d)| !d.draft)
                .map(|(i, _)| i)
                .take(5)
                .collect(),
        );
        let relic = s
            .content
            .archetype(&run.archetype)
            .and_then(|a| a.relics.first());
        let (state, screen) = match mode {
            "reward" | "deckpanel" => (pool, Screen::Reward),
            "chest" => (RunState::Chest(relic.map(|r| r.id.clone())), Screen::Chest),
            "shop" => {
                run.shards = 90;
                let stock = shop_stock(s, relic.map(|r| r.id.clone()));
                (RunState::Shop(stock), Screen::Shop)
            }
            // `bossgear`: the boss's three pieces, one picked.
            "bossgear" => {
                let offer = ["storm_lamp", "road_boots", "pressed_flower"];
                s.flow.set_picked(vec![1]);
                (
                    RunState::Gear(offer.map(str::to_owned).to_vec()),
                    Screen::Gear,
                )
            }
            // `sell`: the Reminder's selling side, a piece picked.
            "sell" => {
                give_gear(&mut run);
                run.shards = 90;
                let stock = shop_stock(s, relic.map(|r| r.id.clone()));
                (RunState::Shop(stock), Screen::Shop)
            }
            "rest" | "prepare" | "rested" => {
                run.start_life = 600;
                (RunState::Rest(RestStep::Choose), Screen::Rest)
            }
            "event" | "choose" | "roll" | "remove" | "staple" | "result" => {
                run.start_life = 600;
                run.shards = 12;
                if named.is_some_and(|id| theater(s, id)) {
                    run.biome = 1;
                }
                let state = named.map_or_else(|| event(mode), EventState::open);
                (RunState::Event(state), Screen::Event)
            }
            // `upgrade:2`: after the boss of the second biome.
            "upgrade" => {
                if named == Some("2") {
                    run.biome = 1;
                    let map = duel_core::run::Map::generate_biome(&s.content, run.seed, 1);
                    run.map = map.expect("a map");
                }
                let top = run.map.floors.len() - 1;
                run.path = vec![(top, 0)];
                let offer = run.upgrades(&s.content);
                s.flow.set_picked(vec![1]);
                (RunState::Upgrade(offer), Screen::Upgrade)
            }
            "over" => {
                // What a win of a save with a locked class would tell.
                s.flow
                    .set_unlocked(vec![duel_core::run::Unlock::Doctrine("lychgate".into())]);
                // And the texts it reveals: the class's next ones, and some of the cards met.
                let met = s.content.cards_from("enemies/thornledger");
                let ids = met.iter().map(|&c| s.content.cards.get(c).id.clone());
                run.met.extend(ids);
                let revealed = run.reveal(&s.content, &Default::default());
                let ids = revealed.iter().map(|&c| s.content.cards.get(c).id.clone());
                s.keeper.save.progress.revealed.extend(ids);
                s.flow.set_revealed(revealed);
                (RunState::Won, Screen::RunOver)
            }
            "lost" => (RunState::Lost, Screen::RunOver),
            _ => (RunState::Map, Screen::Map),
        };
        (run.state, s.screen) = (state, screen);
        s.flow.set_run(Some(run));
    }
}

/// Three pieces worn and three in the bag.
pub(super) fn give_gear(run: &mut duel_core::run::Run) {
    let ids = |all: &[&str]| all.iter().map(|id| (*id).to_owned()).collect();
    run.gear.worn = ids(&["road_knife", "road_boots", "road_map"]);
    run.gear.bag = ids(&["storm_lamp", "patched_coat", "pressed_flower"]);
}

/// An event the second biome alone holds.
fn theater(s: &Session, id: &str) -> bool {
    let holds = |i: usize| {
        let biome = s.content.biome(i);
        biome.is_some_and(|b| b.events.iter().any(|e| e == id))
    };
    holds(1) && !holds(0)
}

fn event(mode: &str) -> EventState {
    let id = match mode {
        "remove" => "forgotten_offering",
        "staple" => "last_campsite",
        "result" => "old_passage",
        _ => "hollow_well",
    };
    EventState::open(id)
}

/// Shelves to look at, without walking to a Reminder.
fn shop_stock(s: &Session, relic: Option<String>) -> ShopStock {
    let cards = s.content.cards.cards.iter().enumerate();
    let cards = cards.filter(|(_, d)| !d.draft).skip(8).take(5);
    ShopStock {
        cards: cards
            .enumerate()
            .map(|(n, (card, _))| Shelf {
                card,
                price: [40, 65, 100, 40, 65][n],
                neutral: n > 2,
            })
            .collect(),
        relic: relic.map(|id| (id, 140)),
        gear: Some(("storm_lamp".to_owned(), 80)),
    }
}
