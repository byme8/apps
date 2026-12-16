use gpui::{App, Div, MouseButton, Rgba, Window, div, prelude::*, px};

use crate::icons;
use crate::table::CHEVRON_HIT_WIDTH;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Disclosure {
    Leaf,
    Collapsed,
    Expanded,
}

pub(crate) fn expanded(disclosure: Disclosure) -> Option<bool> {
    match disclosure {
        Disclosure::Leaf => None,
        Disclosure::Collapsed => Some(false),
        Disclosure::Expanded => Some(true),
    }
}

pub(crate) fn disclosure_slot(
    disclosure: Disclosure,
    color: Rgba,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> Div {
    let overhang = (CHEVRON_HIT_WIDTH - icons::ICON_BOX) / 2.0;
    let slot = div()
        .flex_none()
        .flex()
        .items_center()
        .justify_end()
        .w(px(CHEVRON_HIT_WIDTH - overhang))
        .h_full()
        .ml(px(-overhang));
    if disclosure == Disclosure::Leaf {
        return slot;
    }
    slot.cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            on_toggle(window, cx);
        })
        .child(match disclosure {
            Disclosure::Expanded => icons::chevron_down(color).into_any_element(),
            _ => icons::chevron(color).into_any_element(),
        })
}
