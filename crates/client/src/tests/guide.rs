//! How the game works: its doors, its sections and pages, the cards its lines name.

use super::kit::{key, screen, targets, texts};
use super::{app, fight, start, test_content};
use crate::input::Hover;
use crate::layout::Layout;
use crate::screens::about;
use crate::state::Fight;
use crate::target::{Go, Key, NavGo, OverGo, Target};
use crate::tests::kit::{go, run};
use duel_core::Lang;
use presenter::Screen;

#[test]
fn it_opens_from_the_menu_the_tools_and_the_options_and_goes_back() {
    let mut app = app(Fight::open(test_content().clone(), true).instant());
    go(&mut app, Go::Nav(NavGo::Guide));
    assert_eq!(screen(&mut app), Screen::Guide);
    key(&mut app, Key::Cancel);
    assert_eq!(screen(&mut app), Screen::Menu);

    let mut app = run(2);
    fight(&mut app).set_layout(crate::layout::Layout::Compact);
    go(&mut app, Go::Over(OverGo::RunMenu));
    let tools = fight(&mut app).run_menu_items();
    assert!(
        tools
            .iter()
            .any(|t| t.1 == Target::Screen(Go::Nav(NavGo::Guide)))
    );
    go(&mut app, Go::Nav(NavGo::Guide));
    key(&mut app, Key::Cancel);
    assert_eq!(screen(&mut app), Screen::Map);

    go(&mut app, Go::Nav(NavGo::Options));
    key(&mut app, Key::Cancel);
    assert_eq!(screen(&mut app), Screen::Map);
}

/// Over a fight, nothing under it answers.
#[test]
fn the_fight_waits_under_it() {
    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let mut app =
        app(Fight::new(c.clone(), start(test_content(), &enemy, 5, false), true).instant());
    let turn = fight(&mut app).game().map(|g| g.turn());
    go(&mut app, Go::Nav(NavGo::Guide));
    key(&mut app, Key::EndTurn);
    fight(&mut app).click(Target::EndTurn);
    assert_eq!(fight(&mut app).game().map(|g| g.turn()), turn);
    key(&mut app, Key::Cancel);
    assert_eq!(screen(&mut app), Screen::Fight);
}

/// Every line of every section is on screen, once, on both screens and in both languages.
#[test]
fn the_section_shows_every_line() {
    for lang in Lang::ALL {
        for layout in [Layout::Wide, Layout::Compact] {
            let mut app = app(Fight::open(test_content().clone(), true).instant());
            while fight(&mut app).session.lang() != lang {
                fight(&mut app).session.switch_language();
            }
            fight(&mut app).set_layout(layout);
            go(&mut app, Go::Nav(NavGo::Guide));
            let sections = fight(&mut app).session.content.help_sections(lang);
            for (i, section) in sections.iter().enumerate() {
                go(&mut app, Go::Nav(NavGo::GuideSection(i)));
                let read = texts(&mut app);
                assert!(read.contains(&section.intro), "{}", section.title);
                for line in &section.lines {
                    let times = read.iter().filter(|t| **t == line.text).count();
                    assert_eq!(times, 1, "{lang:?} {layout:?}: {}", line.text);
                }
                assert!(fight(&mut app).chosen(Go::Nav(NavGo::GuideSection(i))));
            }
            assert!(!fight(&mut app).can(Go::Nav(NavGo::GuideSection(sections.len()))));
        }
    }
}

/// A line that names a card has the card's name to point at, and pointing at it tells the card.
#[test]
fn a_named_card_can_be_looked_at() {
    let mut app = app(Fight::open(test_content().clone(), true).instant());
    go(&mut app, Go::Nav(NavGo::Guide));
    let sections = fight(&mut app).session.content.help_sections(Lang::En);
    let (i, card) = sections
        .iter()
        .enumerate()
        .find_map(|(i, s)| Some((i, *s.lines.iter().find_map(|l| l.cards.first())?)))
        .expect("a line names a card");
    go(&mut app, Go::Nav(NavGo::GuideSection(i)));
    let link = Target::Screen(Go::Over(OverGo::Look(card)));
    assert!(targets(&mut app).contains(&link), "no link");
    let [name, _, body] = about(&fight(&mut app), Go::Over(OverGo::Look(card))).expect("tells it");
    assert!(texts(&mut app).contains(&name), "the link names the card");
    assert!(!texts(&mut app).contains(&body), "nothing is pointed at");
    app.world_mut().resource_mut::<Hover>().0 = Some(link);
    app.update();
    assert!(texts(&mut app).contains(&body), "the box shows the card");
}

/// The `?` of a question opens the help on its section; an unknown id opens the first one.
#[test]
fn the_question_mark_opens_its_section() {
    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let mut app =
        app(Fight::new(c.clone(), start(test_content(), &enemy, 5, false), true).instant());
    fight(&mut app).click(Target::Screen(Go::Nav(NavGo::GuideAt("turn"))));
    app.update();
    let f = fight(&mut app);
    assert_eq!(f.session.screen, Screen::Guide);
    let shown = f.session.guide_shown().expect("a section");
    let turn = f.session.content.help_sections(f.session.lang());
    assert_eq!(shown.title, turn[f.session.pages.guide().section].title);
    assert_eq!(
        f.session.pages.guide().section,
        f.session
            .content
            .help
            .sections
            .iter()
            .position(|s| s.id == "turn")
            .unwrap()
    );
}

/// "Show me" places the line's scenario on the fight screen; the player makes its moves, no other, and goes back.
#[test]
fn show_me_plays_the_scenario_and_comes_back() {
    let mut app = app(Fight::open(test_content().clone(), true).instant());
    go(&mut app, Go::Nav(NavGo::Guide));
    let section = fight(&mut app)
        .session
        .content
        .help
        .sections
        .iter()
        .position(|s| s.id == "battle")
        .expect("a battle section");
    go(&mut app, Go::Nav(NavGo::GuideSection(section)));
    let line = (0..30)
        .find(|&i| fight(&mut app).session.can_show_line(i))
        .expect("a line to show");
    go(&mut app, Go::Nav(NavGo::ShowMe(line)));
    assert_eq!(screen(&mut app), Screen::Fight);
    assert!(fight(&mut app).session.demoing());
    // The fight's buttons stay, with the one that leaves it among them.
    app.update();
    app.update();
    assert!(crate::tests::kit::drawn(
        &mut app,
        Go::Watch(crate::target::Watch::Stop)
    ));
    assert!(
        targets(&mut app).contains(&Target::EndTurn),
        "End turn is there"
    );
    // Only the move shown is taken: another is refused, with the hint still there.
    let turn = fight(&mut app).game().map(|g| g.turn());
    fight(&mut app).click(Target::EndTurn);
    assert_eq!(fight(&mut app).game().map(|g| g.turn()), turn);
    assert!(fight(&mut app).session.demo_hint().is_some());
    while let Some(i) = fight(&mut app).session.demo_move() {
        fight(&mut app).session.apply(i);
    }
    // Then two moves of their own, no more.
    let s = &mut fight(&mut app).session;
    assert!(s.demo_done() && !s.demo_locked());
    let mut taken = 0;
    for _ in 0..6 {
        let asked = s
            .bout
            .game()
            .is_some_and(|g| g.window().is_some() || g.prompt().is_some());
        if asked || s.bout.busy() {
            break;
        }
        s.apply(0);
        if s.demo_locked() {
            break;
        }
        taken += 1;
    }
    assert!(taken <= 2, "{taken} free moves");
    go(&mut app, Go::Watch(crate::target::Watch::Stop));
    assert_eq!(screen(&mut app), Screen::Guide);
    assert!(!fight(&mut app).session.demoing());
    app.update();
    assert!(!crate::tests::kit::drawn(
        &mut app,
        Go::Watch(crate::target::Watch::Stop)
    ));
}

/// In a demo of a rule that forbids a move, clicking a card that can do nothing says it is not allowed, with the rule.
#[test]
fn a_forbidden_try_is_refused_aloud() {
    let mut app = app(Fight::open(test_content().clone(), true).instant());
    go(&mut app, Go::Nav(NavGo::Guide));
    let sections = fight(&mut app).session.content.help.sections.len();
    let mut refused = 0;
    for section in 0..sections {
        go(&mut app, Go::Nav(NavGo::GuideSection(section)));
        let lines = fight(&mut app)
            .session
            .guide_shown()
            .map_or(0, |s| s.lines.len());
        for line in 0..lines {
            if !fight(&mut app).session.can_show_line(line) {
                continue;
            }
            go(&mut app, Go::Nav(NavGo::ShowMe(line)));
            while let Some(i) = fight(&mut app).session.demo_move() {
                fight(&mut app).session.apply(i);
                while fight(&mut app).session.bout.busy() {
                    fight(&mut app).play(crate::state::Step::Enemy);
                }
            }
            let f = &mut fight(&mut app);
            let tries = f.session.demo_hint().is_some_and(|h| h.contains("forbids"));
            let open = f
                .game()
                .is_some_and(|g| g.window().is_none() && g.prompt().is_none());
            if tries && open {
                for h in 0..8 {
                    f.click(Target::Hand(h));
                    if f.session
                        .error
                        .as_deref()
                        .is_some_and(|e| e.starts_with("Not allowed:"))
                    {
                        refused += 1;
                        break;
                    }
                }
            }
            go(&mut app, Go::Watch(crate::target::Watch::Stop));
        }
    }
    assert!(refused > 0, "no forbidden try was refused aloud");
}

/// Every "Show me" can be played to its end by the moves it asks for, the enemy's turns in between, with the buttons
/// those moves need on screen.
#[test]
fn every_show_me_can_be_finished() {
    show_mes(true);
}

/// The same with the animations: the clicks wait for what is shown, the enemy's turn runs with the clock.
#[test]
fn every_show_me_can_be_finished_with_the_animations() {
    show_mes(false);
}

fn show_mes(instant: bool) {
    let fight0 = Fight::open(test_content().clone(), true);
    let mut app = app(if instant { fight0.instant() } else { fight0 });
    go(&mut app, Go::Nav(NavGo::Guide));
    let sections = fight(&mut app).session.content.help.sections.len();
    let mut stuck: Vec<String> = Vec::new();
    let mut played = 0;
    for section in 0..sections {
        go(&mut app, Go::Nav(NavGo::GuideSection(section)));
        let lines = fight(&mut app)
            .session
            .guide_shown()
            .map_or(0, |s| s.lines.len());
        let shown: Vec<usize> = (0..lines)
            .filter(|&l| fight(&mut app).session.can_show_line(l))
            .collect();
        for line in shown {
            go(&mut app, Go::Nav(NavGo::ShowMe(line)));
            played += 1;
            let why = play_demo(&mut fight(&mut app), instant);
            if let Some(why) = why {
                stuck.push(format!("section {section} line {line}: {why}"));
            }
            go(&mut app, Go::Watch(crate::target::Watch::Stop));
            assert_eq!(screen(&mut app), Screen::Guide);
        }
    }
    assert!(played > 10, "only {played} demos");
    assert!(stuck.is_empty(), "stuck demos:\n{}", stuck.join("\n"));
}

/// Plays the demonstration on screen through; why it stopped short, if it did. Not `instant`: the clock runs, and
/// a click made while something is shown is refused (the move is tried again later).
fn play_demo(f: &mut Fight, instant: bool) -> Option<String> {
    use crate::state::Step;
    use duel_core::PlayerAction;
    let mut now = 0.0;
    let mut idle = 0;
    for _ in 0..2000 {
        now += 0.05;
        if !instant {
            f.tick(now);
        }
        let waiting = !instant && f.playback.playing();
        if let Some(i) = f.session.demo_move().filter(|_| !waiting) {
            let wanted = f.game().and_then(|g| g.legal_actions().into_iter().nth(i));
            if wanted == Some(PlayerAction::EndTurn) && !f.answers(Target::EndTurn) {
                idle += 1;
            } else if click_move(f, i).is_none() {
                idle = 0;
            } else {
                idle += 1;
            }
        } else if f.session.bout.busy() && instant {
            f.play(Step::Enemy);
        } else if f.session.demo_move().is_none() && !f.session.bout.busy() && !waiting {
            if f.session.demo_done() {
                return answer_open_window(f);
            }
            return Some(format!(
                "waits for a move that is not legal: {:?}",
                f.session.demo_hint()
            ));
        } else {
            idle += 1;
        }
        if idle > 200 {
            let hint = f.session.demo_hint();
            return Some(format!(
                "no progress: {hint:?}, busy {}",
                f.session.bout.busy()
            ));
        }
    }
    Some("no end after 2000 ticks".into())
}

/// Makes the move at `index` of `legal_actions()` with clicks, as the player does: its card, the verb if asked, the
/// choices, then Confirm. Why it could not, if it could not.
fn click_move(f: &mut Fight, index: usize) -> Option<String> {
    let (intent, wanted) = {
        let g = f.game()?;
        let a = g.legal_actions().into_iter().nth(index)?;
        (presenter::Intent::of(g, &a), a)
    };
    let before = f.game().map(|g| g.log().len());
    let moved = |f: &Fight| {
        let g = f.game();
        f.session.demo_move() != Some(index) || g.map(|g| g.log().len()) != before
    };
    let first = super::targets(f, intent.source);
    let Some(first) = first.first() else {
        return Some(format!(
            "{wanted:?}: its source {:?} is not on screen",
            intent.source
        ));
    };
    f.click(*first);
    if !moved(f) && !f.verb_buttons().is_empty() {
        f.click(Target::Verb(intent.verb));
    }
    for p in &intent.picks {
        if moved(f) {
            break;
        }
        match super::targets(f, *p).first() {
            Some(t) => f.click(*t),
            None => return Some(format!("{wanted:?}: choice {p:?} is not on screen")),
        }
    }
    if !moved(f) {
        f.click(Target::Confirm);
    }
    (!moved(f)).then(|| format!("{wanted:?} did not go through by clicks"))
}

/// A demonstration may end with a response window open: the player can still answer it, and the demonstration lets it.
fn answer_open_window(f: &mut Fight) -> Option<String> {
    use duel_core::PlayerAction;
    f.game()?.window()?;
    let pass = f
        .game()?
        .legal_actions()
        .iter()
        .position(|a| *a == PlayerAction::Pass)?;
    click_move(f, pass).or_else(|| {
        f.game()?
            .window()
            .map(|_| "the window stays open after Pass".into())
    })
}

/// A "Show me" button only where there is a move to make, and not a long one.
#[test]
fn every_show_me_has_a_short_move_list() {
    let mut app = app(Fight::open(test_content().clone(), true).instant());
    go(&mut app, Go::Nav(NavGo::Guide));
    let mut long: Vec<String> = Vec::new();
    let sections = fight(&mut app).session.content.help.sections.len();
    for section in 0..sections {
        go(&mut app, Go::Nav(NavGo::GuideSection(section)));
        let shown = fight(&mut app).session.guide_shown().unwrap();
        for line in shown
            .lines
            .iter()
            .filter(|l| fight(&mut app).session.can_show(&l.rule))
        {
            let moves = duel_core::scenario::find(&line.rule).map_or(0, |s| {
                s.steps
                    .iter()
                    .filter(|s| matches!(s, duel_core::scenario::ScenarioStep::Do(_)))
                    .count()
            });
            if !(1..=4).contains(&moves) {
                long.push(format!("{}: {moves} moves", line.rule));
            }
        }
    }
    assert!(long.is_empty(), "{}", long.join("\n"));
}

/// The move the player makes in a "Show me" is animated like any other: what it did waits to be shown.
#[test]
fn a_show_me_move_is_animated() {
    let mut app = app(Fight::open(test_content().clone(), true));
    go(&mut app, Go::Nav(NavGo::Guide));
    let section = fight(&mut app)
        .session
        .content
        .help
        .sections
        .iter()
        .position(|s| s.id == "battle")
        .expect("a battle section");
    go(&mut app, Go::Nav(NavGo::GuideSection(section)));
    let line = (0..30)
        .find(|&i| fight(&mut app).session.can_show_line(i))
        .expect("a line to show");
    go(&mut app, Go::Nav(NavGo::ShowMe(line)));
    let f = &mut fight(&mut app);
    let mut now = 0.0;
    for _ in 0..200 {
        now += 0.05;
        f.tick(now);
    }
    assert!(!f.playback.playing(), "the board is placed, nothing shown");
    let i = f.session.demo_move().expect("a first move");
    assert_eq!(click_move(f, i), None);
    assert!(f.playback.playing(), "the move is shown with its animation");
}
