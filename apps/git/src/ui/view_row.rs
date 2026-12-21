use gpui::{Action, ClickEvent, Context, Div, Stateful, Window, div, prelude::*, px};
use ui_kit_gpui::glyph;
use ui_kit_gpui::theme::space;
use ui_kit_gpui::widgets::{Segment, icon_button, labelled, segmented, tip};

use super::branches::short_ref;
use super::changes::LeftMode;
use super::key_label::with_key;
use super::keys::{Refresh, SEARCH_CONTEXT, SearchToList, ShowCompare, ShowLog};
use super::shell::{Pane, Shell, View};

pub const FILTER_WIDTH: f32 = 320.0;
pub const FILTER_MIN_WIDTH: f32 = 120.0;

impl Shell {
    pub fn refresh_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        labelled(icon_button("refresh", glyph::REDO, None, true), "Refresh")
            .flex_none()
            .occlude()
            .hoverable_tooltip(tip(with_key("Refresh", &Refresh, cx)))
            .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| shell.refresh(cx)))
    }

    pub fn view_controls(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<Div> {
        if self.repo.is_none() || self.changes.mode != LeftMode::Branches {
            return None;
        }
        let labels = self
            .compare
            .as_ref()
            .and_then(|c| c.read(cx).labels.clone());
        let compare_label = match (labels, self.compare_refs.clone()) {
            (Some((a, b)), _) => format!("{a} \u{2194} {b}"),
            (None, Some((a, b))) => {
                format!("Compare {} \u{2194} {}", short_ref(&a), short_ref(&b))
            }
            (None, None) => "Compare".into(),
        };
        let views: [(View, String, &dyn Action); 2] = [
            (View::Log, "Log".to_string(), &ShowLog),
            (View::Compare, compare_label, &ShowCompare),
        ];
        let active = usize::from(self.view == View::Compare);
        let segments = views.into_iter().map(|(view, label, action)| {
            Segment::new(label).tooltip(with_key(view_hint(view), action, cx))
        });
        let this = cx.entity().downgrade();
        let tabs = segmented("view-tabs", segments, active, move |i, _, cx| {
            let view = if i == 0 { View::Log } else { View::Compare };
            let _ = this.update(cx, |shell, cx| shell.show_view(view, cx));
        })
        .occlude();
        let row = div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap(px(space::ITEM_X))
            .child(tabs);
        if self.view == View::Log {
            let filter = div()
                .key_context(SEARCH_CONTEXT)
                .on_action(cx.listener(|shell, _: &SearchToList, window, cx| {
                    shell.pane = Pane::Log;
                    window.focus(&shell.focus, cx);
                }))
                .occlude()
                .flex_shrink(1.0)
                .w(px(FILTER_WIDTH))
                .min_w(px(FILTER_MIN_WIDTH))
                .child(self.log_filter.clone());
            return Some(row.child(filter));
        }
        let compare = self.compare.clone()?;
        let (search, modes, busy) = compare.update(cx, |c, cx| {
            (c.search_bar(cx), c.mode_toggle(cx), c.fork_status(window))
        });
        Some(row.children(search).children(modes).children(busy))
    }
}

fn view_hint(view: View) -> &'static str {
    match view {
        View::Log => "History of the chosen branch",
        View::Compare => "Commits and files that differ between two branches",
    }
}
