use super::*;

#[test]
fn the_stack_keeps_its_sheets_order_whatever_opens_first() {
    let mut n = Navigation::default();
    n.open(Overlay::Report(ReportPanel::default()));
    n.open(Overlay::Deck);
    n.open(Overlay::Log(None));
    n.open(Overlay::Log(Some(2)));
    let sheets: Vec<Sheet> = n.top_down().map(Overlay::sheet).collect();
    assert_eq!(sheets, [Sheet::Report, Sheet::Log, Sheet::Deck]);
    assert_eq!(n.log_page(), Some(2));
    assert!(n.close(Sheet::Log) && !n.close(Sheet::Log));
}

#[test]
fn one_thing_is_read_at_a_time() {
    let mut n = Navigation::default();
    n.open(Overlay::Drawer(Pile::Graveyard));
    n.toggle_reading(Overlay::Deck);
    n.toggle_reading(Overlay::Relics);
    assert!(n.has(Sheet::Relics) && !n.has(Sheet::Deck));
    n.toggle_reading(Overlay::Relics);
    assert!(!n.has(Sheet::Relics));
    assert_eq!(n.drawer(), Some(Pile::Graveyard));
}
