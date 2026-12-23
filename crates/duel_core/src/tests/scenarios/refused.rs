//! Scenarios that must be refused, each with its reason: a wrong board, or a typo that would make a `Cannot` pass.

use crate::scenario::Any;

/// The error of `text`, which must fail and say `why`.
fn refused(text: &str, why: &str) {
    let c = crate::Content::load_default().expect("data/ should load");
    let fight = format!("#![enable(implicit_some)]\n{text}");
    match Any::read(&fight).and_then(|s| s.check(&c)) {
        Ok(()) => panic!("passed, should be refused ({why}):\n{text}"),
        Err(e) => assert!(
            e.contains(why),
            "refused for another reason: {e}\n(wanted: {why})"
        ),
    }
}

#[test]
fn a_board_card_out_of_its_place() {
    let board = |b: &str| format!(r#"(rule: "x", doc: "x", board: (player: ({b})), steps: [])"#);
    refused(
        &board(r#"monsters: ["downbeat"]"#),
        "`downbeat` (Trap) can't be placed in the monster zones",
    );
    refused(
        &board(r#"face_down: ["swell"]"#),
        "can't be placed in the monster zones",
    );
    refused(
        &board(r#"field: "downbeat""#),
        "can't be placed in the field zone",
    );
    refused(&board(r#"set: ["knight"]"#), "can't be placed in `set`");
    refused(
        &board(r#"hand: ["lullaby_engine"]"#),
        "can't be placed in the hand",
    );
    refused(
        &board(r#"extra: ["knight"]"#),
        "can't be placed in the Vestiges",
    );
    refused(
        &board(r#"deck: ["lullaby_engine"]"#),
        "can't be placed in the deck",
    );
    refused(
        &board(r#"equips: [("knight", "sexton")], monsters: ["sexton"]"#),
        "can't be placed in `equips`",
    );
    refused(
        &board(r#"equips: [("os_velvet", "sexton")]"#),
        "isn't among that side's monsters",
    );
    refused(
        &board(r#"counters: [("unfinished_spire", 2)]"#),
        "isn't a face-up spell of that side",
    );
    refused(
        &board(r#"monsters: ["sexton"], materials: [("sexton", ["knight"])]"#),
        "only an Effigy keeps materials",
    );
    refused(&board(r#"held: ["knight"]"#), "`knight`, held, isn't among");
}

#[test]
fn more_powers_than_the_loadout() {
    refused(
        r#"(rule: "x", doc: "x", powers: ["overture", "requiem", "cadenza", "finale"], steps: [])"#,
        "pick at most 3 powers",
    );
}

#[test]
fn a_power_typo_in_a_fight() {
    refused(
        r#"(rule: "x", doc: "x", steps: [Cannot(NextPower("cadenzzza"))])"#,
        "no power `cadenzzza` in the loadout",
    );
}

#[test]
fn a_typo_in_a_run_step() {
    let run = |steps: &str| format!(r#"Run(rule: "x", steps: [{steps}])"#);
    refused(
        &run(r#"ClimbTo(Rest), Go(Rest), Cannot(Swap("sextonn"))"#),
        "unknown card id `sextonn`",
    );
    refused(
        &run(r#"Cannot(Equip(["overturee"]))"#),
        "unknown power `overturee`",
    );
    refused(
        &run(r#"Cannot(Go(Named("ringbornn")))"#),
        "unknown enemy or event id `ringbornn`",
    );
    refused(
        &run(r#"Cannot(Take(["knigth"]))"#),
        "unknown card id `knigth`",
    );
}

#[test]
fn an_unknown_rarity() {
    refused(
        r#"Run(rule: "x", steps: [Go(Fight), Win, Expect((offer: (no_rarity: [Rarish])))])"#,
        "Rarish",
    );
}
