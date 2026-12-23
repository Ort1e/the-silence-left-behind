//! The route screen of a record, with the controller, on a wide screen and a phone.

use super::*;
use crate::tests::kit::all_reached;
use presenter::Screen;

/// A run given up after its first node, then its route.
fn reached(size: (u32, u32)) {
    let mut f = Fight::open(test_content().clone(), true).instant();
    f.session
        .mirror
        .set_limits(crate::tests::challenge::small());
    f.session.open_new_run();
    f.session.setup.seed = "5".to_owned();
    f.session.start_run();
    let node = f.session.flow.run().expect("a run").choices()[0];
    f.session.pick_node(node);
    f.session.abandon();
    f.session.open_records();
    f.session.open_record(0);
    f.session.open_route(false);
    assert_eq!(f.session.screen, Screen::Route);
    f.session.mirror.route_pick(node);
    let (mut app, _) = laid_out_in(f, size);
    all_reached(&mut app, "the route");
}

#[test]
fn everything_on_the_route_is_reached() {
    reached((1920, 1080));
    reached((844, 390));
}
