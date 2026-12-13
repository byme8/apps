use gpui::{Context, prelude::*};
use ui_kit_gpui::widgets::{quiet_button, tip};

use super::diff_pane::{FileDiffPane, PaneState};
use crate::ui::wrap_pref;
use crate::wrap_prefs;

impl FileDiffPane {
    pub(super) fn wrap_toggle(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let path = self
            .title
            .as_ref()
            .map(|t| t.path.clone())
            .unwrap_or_default();
        let on = match self.state {
            PaneState::Loading { .. } => wrap_pref::wraps(&path, cx),
            _ => self.view.read(cx).wrap(),
        };
        let scope = wrap_prefs::describe(&path);
        let (label, hint) = if on {
            (
                "Wrap",
                format!("Long lines wrap in {scope}: click to keep each line on one row"),
            )
        } else {
            (
                "No wrap",
                format!("Long lines scroll sideways in {scope}: click to wrap them"),
            )
        };
        quiet_button("diff-wrap", label, true)
            .flex_none()
            .hoverable_tooltip(tip(hint))
            .on_click(cx.listener(move |this, _, _, cx| {
                wrap_pref::remember(&path, !on, cx);
                this.view.update(cx, |v, cx| v.set_wrap(!on, cx));
            }))
    }
}
