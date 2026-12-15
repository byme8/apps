use gpui::{AnyElement, Context, FocusHandle, Window, div, prelude::*};

use crate::app::DiskView;
use ui_kit_gpui::dialog::fade_in;

mod confirm;
mod errors;
mod focus;

use confirm::confirm;
use errors::errors;
use focus::sync_confirm_focus;

#[derive(Default)]
pub struct DialogsUi {
    confirm_opened: Option<f64>,
    errors_opened: Option<f64>,
    items: Vec<FocusHandle>,
    focus_given: bool,
}

pub fn render(view: &mut DiskView, window: &mut Window, cx: &mut Context<DiskView>) -> AnyElement {
    let now = view.now();
    let s = &view.state;
    let confirm_open = s.pending_delete.is_some() && s.tree.is_some();
    let errors_open = s.show_errors && !s.errors.is_empty();
    let confirm_alpha = fade_in(&mut view.dialogs.confirm_opened, confirm_open, now, window);
    let errors_alpha = fade_in(&mut view.dialogs.errors_opened, errors_open, now, window);

    let mut layer = div().absolute().inset_0();
    if errors_open {
        layer = layer.child(errors(view, errors_alpha, cx));
    }
    sync_confirm_focus(view, confirm_open, window, cx);
    if let Some(dialog) = confirm(view, confirm_alpha, window, cx) {
        layer = layer.child(dialog);
    }
    if !confirm_open && !errors_open {
        return div().into_any_element();
    }
    layer.into_any_element()
}
