use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, ClickEvent, Context, Div, ElementId, IntoElement,
    SharedString, Window, div, prelude::*, px,
};
use ui_kit_gpui::columns::empty_note;
use ui_kit_gpui::glyph;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::motion::ease;
use ui_kit_gpui::split::{SplitState, split};
use ui_kit_gpui::table::CELL_PAD_X;
use ui_kit_gpui::theme::{lerp, palette, radius, space, text};
use ui_kit_gpui::widgets::{quiet_button, quiet_glyph_button, tip};

use super::branches::{ALL_KEY, short_ref};
use super::changes::LeftMode;
use super::compare::BAR_HEIGHT;
use super::keys::{SEARCH_CONTEXT, SearchToList};
use super::shell::{Pane, Shell, View};

const FILTER_WIDTH: f32 = 320.0;
pub const FADE_FLOOR: f32 = 0.4;
const CONTENT_FADE: Duration = Duration::from_millis(200);
const PILL_PAD_X: f32 = 6.0;
const PILL_FILL: f32 = 0.18;
const SIDEBAR_WIDTH: f32 = 340.0;
const SIDEBAR_MIN: f32 = 200.0;
const CONTENT_MIN: f32 = 420.0;

pub fn outer_split() -> SplitState {
    SplitState::fixed(
        gpui::Axis::Horizontal,
        SIDEBAR_WIDTH,
        SIDEBAR_MIN,
        CONTENT_MIN,
    )
}

pub fn sidebar_width(outer: &SplitState, total: f32) -> f32 {
    outer.resolved_first(total).round()
}

pub fn fade_opacity(t: f32) -> f32 {
    FADE_FLOOR + (1.0 - FADE_FLOOR) * t
}

fn cubic_out(t: f32) -> f32 {
    ease(f64::from(t), 1.0)
}

pub fn fade_in(key: impl Into<SharedString>, content: impl IntoElement) -> AnyElement {
    let key: SharedString = key.into();
    let name = key.clone();
    div()
        .size_full()
        .child(content)
        .with_animation(
            ElementId::Name(key),
            Animation::new(CONTENT_FADE).with_easing(cubic_out),
            move |d, t| {
                let opacity = fade_opacity(t);
                let name = name.clone();
                d.opacity(opacity)
                    .debug_selector(move || format!("fade-{name}-{}", (opacity * 10.0).round()))
            },
        )
        .into_any_element()
}

pub fn fade_from_zero(
    key: impl Into<SharedString>,
    duration: Duration,
    row: AnyElement,
) -> AnyElement {
    div()
        .w_full()
        .child(row)
        .with_animation(
            ElementId::Name(key.into()),
            Animation::new(duration).with_easing(cubic_out),
            |d, t| d.opacity(t),
        )
        .into_any_element()
}

pub fn hint_pill(hint: String, cells_width: f32) -> Div {
    let p = palette();
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .right(px(space::ROW_INSET_X + cells_width + CELL_PAD_X))
        .flex()
        .items_center()
        .child(
            div()
                .px(px(PILL_PAD_X))
                .rounded(px(radius::MARK))
                .bg(lerp(p.panel, p.text_dim, PILL_FILL))
                .text_size(px(text::SMALL))
                .text_color(p.text_dim)
                .child(hint),
        )
}

impl Shell {
    pub fn fit_outer(&self, cx: &App) {
        let content = match (&self.repo, self.changes.mode, self.view, &self.compare) {
            (None, ..) | (_, LeftMode::Changes, ..) => CONTENT_MIN,
            (_, _, View::Compare, Some(compare)) => compare.read(cx).min_width(),
            _ => self.splits.bottom.min_extent(),
        };
        self.splits.outer.set_min_second(content.max(CONTENT_MIN));
    }

    pub fn scope_label(&self) -> String {
        if self.scope_key == ALL_KEY {
            return "All branches".into();
        }
        format!("Branch {}", short_ref(&self.scope_key))
    }

    pub fn body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.repo.is_none() {
            if self.workspace.is_some() && !self.opening {
                let left = self.left_pane(window, cx);
                let right = empty_note("Select a repository to see its history.");
                return split("outer-split", &self.splits.outer, left, right).into_any_element();
            }
            if self.opening {
                return empty_note("Opening repository...").into_any_element();
            }
            return self
                .start_screen(cx)
                .inspect_as("start screen")
                .into_any_element();
        }
        let branches = self.left_pane(window, cx);
        if self.changes.mode == LeftMode::Changes {
            let diff = self.changes.diff.clone().map(|d| d.into_any_element());
            let right = fade_in("right-changes", div().size_full().children(diff));
            return split("outer-split", &self.splits.outer, branches, right).into_any_element();
        }
        let (center, key) = match (self.view, self.compare.clone()) {
            (View::Compare, Some(compare)) => {
                let pair = self.compare_refs.clone().unwrap_or_default();
                (
                    compare.inspect_as("compare").into_any_element(),
                    format!("center-compare-{}-{}", pair.0, pair.1),
                )
            }
            _ => {
                let diff = self
                    .diff
                    .clone()
                    .map(|d| d.into_any_element())
                    .unwrap_or_else(|| div().into_any_element());
                let details = self.details_pane(cx).inspect_as("details");
                let bottom = split("bottom-split", &self.splits.bottom, details, diff);
                let log = self.log_pane(cx).inspect_as("log");
                (
                    split("center-split", &self.splits.center, log, bottom).into_any_element(),
                    format!("center-log-{}", self.scope_key),
                )
            }
        };
        let right = div()
            .flex()
            .flex_col()
            .size_full()
            .child(self.view_row(window, cx).inspect_as("view bar"))
            .child(div().flex_1().min_h_0().child(fade_in(key, center)));
        split("outer-split", &self.splits.outer, branches, right).into_any_element()
    }

    fn view_row(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let p = palette();
        let tab = |id: &'static str, label: String, view: View, active: bool| {
            quiet_button(id, label, true)
                .flex_none()
                .when(active, |b| b.bg(p.select).text_color(p.text_strong))
                .on_click(
                    cx.listener(move |shell, _: &ClickEvent, _, cx| shell.show_view(view, cx)),
                )
        };
        let tabs = self.compare_refs.clone().map(|(a, b)| {
            let (a, b) = (short_ref(&a), short_ref(&b));
            div()
                .flex()
                .flex_none()
                .gap(px(2.0))
                .child(tab(
                    "view-log",
                    "Log".into(),
                    View::Log,
                    self.view == View::Log,
                ))
                .child(tab(
                    "view-compare",
                    format!("Compare {a} ↔ {b}"),
                    View::Compare,
                    self.view == View::Compare,
                ))
        });
        let compare = self.compare.clone().filter(|_| self.view == View::Compare);
        let (fork, modes) = compare.map_or((None, None), |c| {
            c.update(cx, |c, cx| (c.fork_status(window), c.mode_toggle(cx)))
        });
        let filter = (self.view == View::Log).then(|| {
            div()
                .key_context(SEARCH_CONTEXT)
                .on_action(cx.listener(|shell, _: &SearchToList, window, cx| {
                    shell.pane = Pane::Log;
                    window.focus(&shell.focus, cx);
                }))
                .flex_shrink(1.0)
                .w(px(FILTER_WIDTH))
                .min_w(px(160.0))
                .child(self.log_filter.clone())
        });
        let scope = (self.view == View::Log).then(|| {
            div()
                .flex_none()
                .text_color(p.text_dim)
                .child(self.scope_label())
        });
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(space::ITEM_X))
            .h(px(BAR_HEIGHT))
            .px(px(space::ITEM_X))
            .border_b_1()
            .border_color(p.line)
            .bg(p.panel)
            .children(tabs)
            .children(fork)
            .children(filter)
            .child(div().flex_1())
            .children(modes)
            .children(scope)
            .child(
                quiet_glyph_button("refresh", glyph::REDO, "Refresh", true)
                    .flex_none()
                    .tooltip(tip("Reload branches and history (F5)"))
                    .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| shell.refresh(cx))),
            )
    }
}
