use crate::card::{CardDef, Filter, Trigger};
use crate::describe::*;
use crate::test_support::test_content;
use crate::{Content, Lang};

fn text(id: &str) -> String {
    let c = test_content();
    let d = c.cards.get(c.cards.id(id));
    c.display_text(Lang::Fr, d, d.enemy)
}

#[test]
fn player_cards() {
    assert_eq!(
        text("lyre_wraith"),
        "Cimetière : bannissez cette carte ; invoquez spécialement 1 monstre Forgeglas depuis votre deck. Une fois par tour."
    );
    assert_eq!(
        text("brass_lament"),
        "À l'invocation : vous pouvez éroder 2 ; ajouter 1 carte Forgeglas de votre deck à votre main."
    );
    assert_eq!(
        text("lullaby_engine"),
        "1 monstre Forgeglas (hors Cortège). Ne peut pas servir de matériau Effigie. À l'invocation : vous pouvez défausser 1 carte ; ajouter 1 magie de terrain Forgeglas ou monstre Reliquaire de votre deck à votre main."
    );
    assert_eq!(
        text("downbeat"),
        "Quand l'adversaire attaque : détruisez le monstre attaquant. Cimetière : bannissez cette carte ; piochez 1 carte."
    );
    assert_eq!(
        text("reprise"),
        "Mélangez dans votre deck jusqu'à 3 monstres Machine ou magies de terrain Forgeglas parmi vos cartes bannies, puis, si au moins 2 cartes ont été mélangées, piochez 1 carte."
    );
    assert_eq!(
        text("swell"),
        "Quand l'adversaire active un effet de monstre : annulez cet effet ; détruisez le monstre dont l'effet est annulé. Quand l'adversaire active une carte magie : annulez cet effet. Cimetière : bannissez cette carte ; piochez 1 carte."
    );
}

#[test]
fn enemy_cards() {
    assert_eq!(text("rb_toothbearer"), "Relais : son ATK devient 1400.");
    assert_eq!(
        text("rb_sandwarden"),
        "Arrive en position de défense : il protège, mais n'attaque pas. Relais : sa DEF devient 1400."
    );
    assert_eq!(
        text("rb_overgrown_ring"),
        "Chaque relais ajoute 1 compteur (max 4). Les monstres Arénides gagnent 200 ATK par compteur."
    );
    assert_eq!(
        text("gl_levanter"),
        "Arrive en position de défense : il protège, mais n'attaque pas. À l'invocation : les monstres Glaneurs que vous contrôlez gagnent 300 ATK jusqu'à la fin de ce tour."
    );
    assert_eq!(
        text("rb_last_toll"),
        "Infligez 1000 dégâts si l'adversaire ne contrôle aucun monstre."
    );
}

/// One sentence of the whole game, whichever card has it.
fn some_card_says(fr: &str) {
    let c = test_content();
    let mut all = c
        .cards
        .cards
        .iter()
        .map(|d| c.display_text(Lang::Fr, d, d.enemy));
    assert!(all.any(|t| t.contains(fr)), "no card says: {fr}");
}

#[test]
fn materials_choices_and_burrowers() {
    some_card_says(
        "2 monstres Machine de même niveau, ou 1 monstre Cortège Forgeglas. À l'invocation : vous pouvez détacher 1 matériau ; bannir 1 carte contrôlée par l'adversaire, ou attacher à ce monstre, comme matériau, 1 monstre Machine parmi vos cartes bannies.",
    );
    some_card_says("Annulez la première attaque déclarée contre vous, une fois par tour.");
    some_card_says("3 monstres dont 1 monstre Cortège.");
    some_card_says(
        "1 héraut et au moins 1 monstre Glaneur non héraut, pour un total d'exactement 8 niveaux.",
    );
    some_card_says(
        "Se pose face cachée. Émerge quand un autre de vos monstres est détruit. À l'émergence : divisez par deux l'ATK du monstre de l'adversaire qui a la plus haute ATK.",
    );
}

#[test]
fn a_filter_always_has_a_noun() {
    let f = Filter {
        archetype: Some("ringborn".into()),
        ..Filter::default()
    };
    let c = test_content();
    let say = |noun, plural| filter_text(c.language(Lang::Fr), &f, noun, plural);
    assert_eq!(say(Noun::Monster, true), "monstres Arénides");
    assert_eq!(say(Noun::Card, true), "cartes Arénides");
    assert_eq!(say(Noun::Card, false), "carte Arénide");
}

#[test]
fn a_tag_reads_in_its_language() {
    let c = test_content();
    let tag = |lang, id| tag_text(c.language(lang), id).to_owned();
    assert_eq!(tag(Lang::Fr, "reliquary"), "Reliquaire");
    assert_eq!(tag(Lang::En, "reliquary"), "Reliquary");
    assert_eq!(tag(Lang::Fr, "unknown"), "unknown");
}

/// Accents are capitalized too.
#[test]
fn a_sentence_starts_with_a_capital() {
    assert_eq!(capitalize("à l'invocation"), "À l'invocation");
    assert_eq!(capitalize("émerge"), "Émerge");
}

/// Every text of the game, in both languages.
fn every_text(c: &Content) -> Vec<(String, String)> {
    let both = |f: &dyn Fn(Lang) -> String| (f(Lang::En), f(Lang::Fr));
    let mut out = Vec::new();
    for d in c.cards.cards.iter().filter(|d| !d.draft) {
        out.push(both(&|l| c.display_text(l, d, d.enemy)));
        for cost in d.effects.iter().filter_map(|e| e.cost.as_ref()) {
            out.push(both(&|l| cost_text(c.language(l), cost)));
        }
        if let Some(h) = hint(d) {
            out.push(both(&|l| hint_text(c.language(l), &h)));
        }
    }
    let powers = c.archetypes.iter().flat_map(|a| &a.powers);
    out.extend(powers.map(|p| both(&|l| action_text(c.language(l), &p.action))));
    let relics = c.archetypes.iter().flat_map(|a| &a.relics);
    let relics = relics.chain(&c.relics).filter(|r| r.implemented());
    out.extend(relics.map(|r| both(&|l| c.relic_text(l, r))));
    let choices = c.events.iter().flat_map(|e| &e.choices);
    out.extend(choices.map(|x| both(&|l| choice_text(c.language(l), c, x))));
    out
}

#[test]
fn every_text_is_in_french() {
    let all = every_text(test_content());
    assert!(all.len() > 100);
    for (en, fr) in all {
        // An event choice can do nothing ("Leave.").
        assert_eq!(en.is_empty(), fr.is_empty(), "{en} / {fr}");
        assert!(en.is_empty() || en != fr, "{fr}");
        let padded = format!(" {} ", fr.to_lowercase());
        let twice = fr.contains("Une fois par tour, annulez") && fr.ends_with("Une fois par tour.");
        assert!(!twice, "{fr}");
        for word in [" the ", " your ", " you ", "monster", " card ", "spell"] {
            assert!(!padded.contains(word), "{word}: {fr}");
        }
    }
}

/// After "vous pouvez", every verb of the sentence is an infinitive.
fn check_moods(text: &str) {
    for part in text.split("vous pouvez ").skip(1) {
        let sentence = part.split('.').next().unwrap_or_default();
        for word in sentence.split(|c: char| !c.is_alphabetic()) {
            let imperative = word.ends_with("ez") && word != "contrôlez";
            assert!(!imperative, "{word}: {text}");
        }
    }
}

#[test]
fn you_can_takes_an_infinitive() {
    for (_, fr) in every_text(test_content()) {
        check_moods(&fr);
    }
}

/// Also for the actions no "you can" uses today.
#[test]
fn an_optional_summon_effect_reads_well() {
    let c = test_content();
    let cards: Vec<&CardDef> = c.cards.cards.iter().filter(|d| !d.draft).collect();
    for e in cards.iter().flat_map(|d| &d.effects) {
        let mut e = e.clone();
        e.trigger = Trigger::OnSummon;
        e.mandatory = false;
        let text = effect_text(c.language(Lang::Fr), &e);
        // A lasting fact is quoted as it is.
        if !text.contains("appliquer cet effet") {
            check_moods(&text);
        }
    }
}

#[test]
fn an_enemy_never_chooses() {
    let c = test_content();
    for d in c.cards.cards.iter().filter(|d| d.enemy) {
        let text = c.display_text(Lang::Fr, d, d.enemy);
        let choice = text.to_lowercase().contains("vous pouvez");
        assert!(!choice, "{}: {text}", d.id);
    }
}

#[test]
fn every_race_has_a_french_name() {
    // Written the same in both languages.
    let same = ["machine", "dragon", "pyro", "reptile", "zombie"];
    let c = test_content();
    for race in c.cards.cards.iter().filter_map(|d| d.race.as_deref()) {
        let [en, fr] = Lang::ALL.map(|l| race_text(c.language(l), race));
        assert!(fr != en || same.contains(&race), "{race}");
    }
    assert_eq!(race_text(c.language(Lang::Fr), "unknown"), "unknown");
}
