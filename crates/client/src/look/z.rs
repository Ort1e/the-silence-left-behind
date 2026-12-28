//! Every `GlobalZIndex` of the game, by name. A larger level is drawn over a smaller one. The order
//! below is the one the test checks; a card on the board takes its own level from its `Home`.

/// Behind the fight's board, when a screen is not over it.
pub const BACKDROP_UNDER: i32 = -10;

/// The fight's reading panel for a hovered card: a wide screen's, a phone's.
pub const PREVIEW_WIDE: i32 = 40;
pub const PREVIEW_PHONE: i32 = 90;

/// The prompt: its bar, then the buttons and panels over the board.
pub const PROMPT_BAR: i32 = 20;
/// The chain's numbers: over the cards, played ones included.
pub const CHAIN_MARK: i32 = 35;
pub const PROMPT_TAGS: i32 = 60;
pub const DRAWER: i32 = 60;
pub const PROMPT_PICKER: i32 = 70;
pub const PROMPT_VERBS: i32 = 80;
pub const PROMPT_END: i32 = 90;

/// A card of the board while it is lifted, moving, attacking, passing or dragged.
pub const CARD_RAISED: i32 = 50;
pub const CARD_MOVING: i32 = 52;
pub const CARD_ATTACKING: i32 = 53;
pub const CARD_PASSING: i32 = 54;
pub const CARD_DRAGGED: i32 = 100;

/// Over the cards: the attack arrow, banners, floating text.
pub const ARROW_SHAFT: i32 = 95;
pub const ARROW_HEAD: i32 = 96;
pub const BANNER: i32 = 97;
pub const FLOATING_TEXT: i32 = 98;

/// The screens' layer, over the whole fight, and just under it the backdrop of a screen.
pub const SCREEN: i32 = 200;
pub const BACKDROP_OVER: i32 = SCREEN - 1;
/// The replay's bar, over its screen.
pub const WATCH_BAR: i32 = SCREEN + 5;
/// The run menu: the click-away shade, then the panel.
pub const TOOLS_SHADE: i32 = SCREEN + 30;
pub const TOOLS: i32 = SCREEN + 31;
/// The options' choice list: the click-away shade, then the panel.
pub const DROPDOWN_SHADE: i32 = SCREEN + 32;
pub const DROPDOWN: i32 = SCREEN + 33;
/// A hint box, over the run menu.
pub const HINT: i32 = SCREEN + 35;
/// The confirm dialog: its shade, its box, its buttons. Over a hint.
pub const CONFIRM_SHADE: i32 = SCREEN + 40;
pub const CONFIRM: i32 = SCREEN + 41;
pub const CONFIRM_BUTTONS: i32 = SCREEN + 42;
/// While the cards of a screen are being built: over everything but the fade.
pub const LOADING: i32 = SCREEN + 45;
/// What a term means, over any text that says it.
pub const TERM: i32 = SCREEN + 48;
/// The fade between screens, then the pad's cursor on top of everything.
pub const FADE: i32 = SCREEN + 50;
pub const CURSOR: i32 = SCREEN + 60;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_are_strictly_ordered() {
        let order = [
            BACKDROP_UNDER,
            PROMPT_BAR,
            PREVIEW_WIDE,
            CARD_RAISED,
            CARD_MOVING,
            CARD_ATTACKING,
            CARD_PASSING,
            DRAWER,
            PROMPT_PICKER,
            PROMPT_VERBS,
            PROMPT_END,
            ARROW_SHAFT,
            ARROW_HEAD,
            BANNER,
            FLOATING_TEXT,
            CARD_DRAGGED,
            BACKDROP_OVER,
            SCREEN,
            WATCH_BAR,
            TOOLS_SHADE,
            TOOLS,
            DROPDOWN_SHADE,
            DROPDOWN,
            HINT,
            CONFIRM_SHADE,
            CONFIRM,
            CONFIRM_BUTTONS,
            LOADING,
            TERM,
            FADE,
            CURSOR,
        ];
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
    }

    #[test]
    fn some_levels_are_shared_on_purpose() {
        // The phone's preview sits at the prompt's end; the drawer at its tags.
        assert_eq!(PREVIEW_PHONE, PROMPT_END);
        assert_eq!(DRAWER, PROMPT_TAGS);
    }
}
