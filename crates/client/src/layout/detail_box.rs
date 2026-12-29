//! The DetailBox's rect: the right third of the Panel.

use crate::layout::{panel, sizes};
use bevy::math::Rect;

pub fn area() -> Rect {
    let p = panel::inner();
    let w = (p.width() - 2.0 * sizes::SPACE_L) / 3.0;
    Rect::new(p.max.x - w, p.min.y, p.max.x, p.max.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_the_right_third_of_the_panel() {
        assert_eq!(area(), Rect::new(1288.0, 88.0, 1896.0, 942.0));
        let p = panel::area();
        assert!(p.contains(area().min) && p.contains(area().max));
    }
}
