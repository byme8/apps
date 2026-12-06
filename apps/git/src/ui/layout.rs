use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Context, Div, ElementId, IntoElement, MouseDownEvent,
    SharedString, Window, div, prelude::*, px,
};
use ui_kit_gpui::columns::empty_note;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::motion::ease;
use ui_kit_gpui::split::{SplitState, split};
use ui_kit_gpui::table::CELL_PAD_X;
use ui_kit_gpui::theme::{lerp, palette, radius, space, text};

use super::changes::LeftMode;
use super::shell::{Pane, Shell, View};

pub const FADE_FLOOR: f32 = 0.4;
const CONTENT_FADE: Duration = Duration::from_millis(200);
const PILL_PAD_X: f32 = 6.0;
const PILL_FILL: f32 = 0.18;
const SIDEBAR_WIDTH: f32 = 280.0;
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
            (None, ..) | (_, LeftMode::Changes | LeftMode::Files | LeftMode::Repos, ..) => {
                CONTENT_MIN
            }
            (_, _, View::Compare, Some(compare)) => compare.read(cx).min_width(),
            _ => self.splits.bottom.min_extent(),
        };
        self.splits.outer.set_min_second(content.max(CONTENT_MIN));
    }

    pub fn body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.at_folder() && !self.opening {
            let left = self.left_pane(window, cx);
            let right = fade_in("right-folder", self.folder_summary(cx));
            return split("outer-split", &self.splits.outer, left, right).into_any_element();
        }
        if self.repo.is_none() {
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
        if self.changes.mode == LeftMode::Files {
            let view = self.files.view.clone().map(|d| d.into_any_element());
            let right = fade_in("right-files", div().size_full().children(view));
            return split("outer-split", &self.splits.outer, branches, right).into_any_element();
        }
        let (center, key) = match (self.view, self.compare.clone()) {
            (View::Compare, Some(compare)) => {
                let pair = self.compare_refs.clone().unwrap_or_default();
                let keyed = self.pane != Pane::Branches && self.focus.is_focused(window);
                compare.update(cx, |c, _| c.keyed = keyed);
                let claim = cx.listener(|shell: &mut Shell, _: &MouseDownEvent, window, cx| {
                    if shell.pane == Pane::Branches {
                        shell.pane = Pane::Log;
                    }
                    window.focus(&shell.focus, cx);
                    cx.notify();
                });
                (
                    div()
                        .size_full()
                        .capture_any_mouse_down(claim)
                        .child(compare.inspect_as("compare"))
                        .into_any_element(),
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
        let right = fade_in(key, center);
        split("outer-split", &self.splits.outer, branches, right).into_any_element()
    }
}
