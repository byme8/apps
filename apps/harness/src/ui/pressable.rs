use gpui::{Div, MouseButton, SharedString, Stateful, prelude::*, transparent_black};
use ui_kit_gpui::snapshot;
use ui_kit_gpui::theme::palette;
use ui_kit_gpui::widgets::labelled;

pub fn pressable(element: Stateful<Div>, label: impl Into<SharedString>) -> Stateful<Div> {
    let p = palette();
    let label = label.into();
    labelled(element, label.clone())
        .relative()
        .children(snapshot::control("pressable", &label, true))
        .tab_index(0)
        .border_1()
        .border_color(transparent_black())
        .focus_visible(move |s| s.border_color(p.primary))
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
}
