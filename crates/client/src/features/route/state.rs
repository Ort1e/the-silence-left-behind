//! The route screen: whose, which biome, which stop.

use crate::state::Fight;
use crate::state::{Act, when};
use crate::target::Route;
use presenter::Screen;

impl Fight {
    pub(crate) fn route_action(&self, go: Route) -> Option<Act> {
        let s = &self.session;
        let on = |x: Screen| s.screen == x;
        let route = s.mirror.route().filter(|_| on(Screen::Route));
        match go {
            Route::Replay => when(s.can_replay_stop(), |f| {
                f.session.replay_stop();
                if f.session.mirror.watching() {
                    f.new_replay();
                }
            }),
            Route::Of(bot) => {
                let here = on(Screen::ChallengeOver) || on(Screen::Route);
                when(here && s.has_route(bot), move |f| f.session.open_route(bot))
            }
            Route::Biome(i) => when(route.is_some_and(|r| i < r.legs.len()), move |f| {
                f.session.mirror.route_leg(i);
            }),
            Route::Stop(node) => {
                let leg = route.and_then(|r| r.legs.get(r.leg));
                let on_path = leg.is_some_and(|l| l.path.contains(&node));
                when(on_path, move |f| f.session.mirror.route_pick(node))
            }
        }
    }

    pub(crate) fn route_chosen(&self, go: Route) -> bool {
        let Some(r) = &self.session.mirror.route() else {
            return false;
        };
        match go {
            Route::Of(bot) => r.bot == bot,
            Route::Biome(i) => r.leg == i,
            Route::Replay => false,
            Route::Stop(node) => self
                .session
                .mirror
                .picked_stop()
                .is_some_and(|(_, stop)| stop.node == node),
        }
    }
}
