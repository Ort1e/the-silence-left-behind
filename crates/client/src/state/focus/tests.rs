use super::*;

fn at(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_center_size(Vec2::new(x, y), Vec2::new(w, h))
}

#[test]
fn a_grid_is_walked_by_rows_and_columns() {
    let grid: Vec<Rect> = (0..9)
        .map(|i| at((i % 3) as f32 * 100.0, (i / 3) as f32 * 100.0, 80.0, 80.0))
        .collect();
    let go = |from: usize, d| next(grid[from], &grid, d);
    assert_eq!(go(4, Dir::Up), Some(1));
    assert_eq!(go(4, Dir::Down), Some(7));
    assert_eq!(go(4, Dir::Left), Some(3));
    assert_eq!(go(4, Dir::Right), Some(5));
    assert_eq!(go(0, Dir::Up), None, "no wrapping");
    assert_eq!(go(2, Dir::Right), None);
}

/// What faces the box comes before what is closer but off to the side.
#[test]
fn what_is_in_line_wins() {
    let boxes = [at(0.0, 0.0, 100.0, 40.0), at(150.0, 60.0, 40.0, 40.0)];
    let from = at(0.0, 200.0, 100.0, 40.0);
    assert_eq!(next(from, &boxes, Dir::Up), Some(0));
}

/// A wide button under two narrow ones: each of them goes down to it, and it goes back up.
#[test]
fn a_wide_box_is_reached_from_each_box_above() {
    let boxes = [
        at(50.0, 0.0, 90.0, 40.0),
        at(150.0, 0.0, 90.0, 40.0),
        at(100.0, 60.0, 200.0, 40.0),
    ];
    for above in 0..2 {
        assert_eq!(next(boxes[above], &boxes, Dir::Down), Some(2));
    }
    assert!(matches!(next(boxes[2], &boxes, Dir::Up), Some(0 | 1)));
    assert_eq!(next(boxes[0], &boxes, Dir::Right), Some(1));
}

/// Cards of a hand overlap: left and right go through them one by one.
#[test]
fn overlapping_cards_are_walked_one_by_one() {
    let hand: Vec<Rect> = (0..6)
        .map(|i| at(i as f32 * 70.0, 500.0 - (i % 2) as f32 * 3.0, 120.0, 170.0))
        .collect();
    for i in 0..5 {
        assert_eq!(next(hand[i], &hand, Dir::Right), Some(i + 1));
        assert_eq!(next(hand[i + 1], &hand, Dir::Left), Some(i));
    }
}

/// The focused card of a hand is raised: its neighbours aren't below it for that.
#[test]
fn a_raised_card_has_no_neighbour_below() {
    let hand = [
        at(0.0, 520.0, 150.0, 250.0),
        at(138.0, 490.0, 150.0, 270.0),
        at(276.0, 520.0, 150.0, 250.0),
    ];
    assert_eq!(next(hand[1], &hand, Dir::Down), None);
    assert_eq!(next(hand[0], &hand, Dir::Up), None);
    assert_eq!(next(hand[1], &hand, Dir::Left), Some(0));
}

#[test]
fn nearest_and_first() {
    let boxes = [
        at(300.0, 10.0, 9.0, 9.0),
        at(10.0, 12.0, 9.0, 9.0),
        at(0.0, 400.0, 9.0, 9.0),
    ];
    let all = || boxes.iter().copied().enumerate();
    assert_eq!(first(all()), Some(1), "same row: the leftmost");
    assert_eq!(nearest(Vec2::new(5.0, 390.0), all()), Some(2));
    assert_eq!(first(std::iter::empty()), None);
}
