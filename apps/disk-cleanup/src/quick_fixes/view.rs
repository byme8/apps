use gpui::{Context, Div, ElementId, SharedString, Stateful, Window, div, prelude::*, px};

use super::jobs::{QuickFixes, Row};
use super::{CATEGORIES, Category};

use crate::theme::{self, space, text};
use ui_kit_gpui::dialog::checkbox_enabled;
use ui_kit_gpui::inspect::{self, InspectExt};
use ui_kit_gpui::scrollbar::{HIT_WIDTH, scrollbar};
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::widgets::{button, labelled};

fn control(
    id: impl Into<ElementId>,
    label: &str,
    accessible_label: impl Into<SharedString>,
    enabled: bool,
) -> Stateful<Div> {
    labelled(button(id, label.to_owned(), enabled), accessible_label)
}

impl Render for QuickFixes {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        inspect::begin_frame(false, cx);
        let p = theme::palette();
        let active = self.any_active();
        if active {
            window.request_animation_frame();
        }
        let can_refresh = !active && !self.cleaning;
        let mut refresh = control(
            "check-all",
            "Check again",
            "Check all categories again",
            can_refresh,
        );
        if can_refresh {
            refresh = refresh.on_click(cx.listener(|this, _, _, cx| this.check_all(cx)));
        }
        let count = self.selected_count();
        let can_clean = count > 0 && !active && !self.cleaning;
        let label = if self.cleaning {
            "Cleaning…".to_owned()
        } else if count > 0 {
            format!("Clean selected ({count})…")
        } else {
            "Clean selected…".to_owned()
        };
        let mut clean = control("clean-selected", &label, label.clone(), can_clean);
        if can_clean {
            clean = clean
                .on_click(cx.listener(|this, _, window, cx| this.confirm_selection(window, cx)));
        }
        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(space::ITEM_X))
            .pb(px(space::ITEM_X))
            .child(
                div()
                    .flex_1()
                    .text_color(p.text_dim)
                    .child("Estimated disk usage for developer tools"),
            )
            .child(refresh)
            .child(clean)
            .inspect_as("quick fixes header");
        let mut list = div()
            .id("quick-fixes-list")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .pr(px(HIT_WIDTH))
            .flex()
            .flex_col();
        let now = self.now(cx);
        for (index, (category, row)) in CATEGORIES.iter().zip(&self.rows).enumerate() {
            let enabled = !self.cleaning && row.activity.is_none();
            let action = render_actions(index, category, row, enabled, now, cx);
            list = list.child(
                render_row(index, category, row, self.cleaning, cx)
                    .child(action)
                    .inspect_as("quick fix"),
            );
        }
        let root = ui_kit_gpui::focus::focus_home(div(), &self.focus)
            .track_focus(&self.focus)
            .key_context(ui_kit_gpui::focus::TAB_ORDER_CONTEXT);
        ui_kit_gpui::focus::tab_order(root)
            .size_full()
            .flex()
            .flex_col()
            .p(px(crate::theme::layout::STATUS_PAD_X))
            .bg(p.canvas)
            .font_family(theme::fonts(cx).body.clone())
            .text_size(px(text::BODY))
            .text_color(p.text)
            .child(header)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(list)
                    .child(scrollbar("quick-fixes-scrollbar", self.scroll.clone()))
                    .inspect_as("quick fixes list"),
            )
            .child(ui_kit_gpui::snapshot::probe())
            .inspect_as("quick fixes")
    }
}

#[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
fn render_actions(
    index: usize,
    category: &Category,
    row: &Row,
    enabled: bool,
    now: f64,
    cx: &mut Context<QuickFixes>,
) -> Div {
    let p = theme::palette();
    let mut actions = div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(space::ITEM_X));
    if let Some(activity) = row.activity {
        actions = actions
            .child(spinner(now, 14.0, p.accent))
            .child(div().text_color(p.text_dim).child(activity));
    } else if let Some(finding) = &row.finding {
        actions = actions.child(
            div()
                .text_color(p.text_strong)
                .child(finding.usage.clone())
                .inspect_as("quick fix usage"),
        );
    }

    #[cfg(target_os = "macos")]
    if row.activity.is_none() && matches!(category.source, super::Source::Runtimes) {
        let mut open = control(
            "quick-fixes-open-xcode",
            "Open Xcode",
            "Open Xcode",
            enabled,
        );
        if enabled {
            open = open.on_click(cx.listener(move |this, _, _, cx| this.open_xcode(index, cx)));
        }
        actions = actions.child(open);
    }

    actions
}

fn render_row(
    index: usize,
    category: &Category,
    row: &Row,
    cleaning: bool,
    cx: &mut Context<QuickFixes>,
) -> Div {
    let p = theme::palette();
    let mut description = div().flex_1().min_w_0();
    let has_target = row
        .finding
        .as_ref()
        .is_some_and(|finding| finding.target.is_some());
    if has_target {
        let enabled = !cleaning && row.can_clean();
        let mut checkbox = checkbox_enabled(
            format!("quick-fix-selection-{index}"),
            category.title,
            row.selected,
            enabled,
        )
        .font_weight(theme::STRONG);
        if enabled {
            checkbox = checkbox
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_selection(index, cx)));
        }
        description = description.child(checkbox);
    } else {
        description = description.child(div().font_weight(theme::STRONG).child(category.title));
    }
    description = description.child(
        div()
            .text_size(px(text::SMALL))
            .text_color(p.text_dim)
            .child(category.detail),
    );
    let error = row
        .finding
        .as_ref()
        .and_then(|finding| finding.error.as_ref());
    for note in row
        .note
        .iter()
        .chain(error)
        .filter(|_| row.activity.is_none())
    {
        description = description.child(
            div()
                .text_size(px(text::SMALL))
                .text_color(p.text_dim)
                .child(note.clone()),
        );
    }
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(space::ITEM_X))
        .py(px(4.0))
        .border_t_1()
        .border_color(p.line)
        .child(description)
}
