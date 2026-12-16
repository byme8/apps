use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Axis, Context, Div, ElementId, IntoElement,
    MouseDownEvent, SharedString, Window, div, prelude::*, px,
};
use ui_kit_gpui::columns::empty_note;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::motion::ease;
use ui_kit_gpui::split::{SplitState, split};
use ui_kit_gpui::table::CELL_PAD_X;
use ui_kit_gpui::theme::{lerp, palette, radius, space, text};

use super::shell::{Pane, Shell, Splits, View};

pub const FADE_FLOOR: f32 = 0.4;
const CONTENT_FADE: Duration = Duration::from_millis(200);
const PILL_PAD_X: f32 = 6.0;
const PILL_FILL: f32 = 0.18;
const SIDEBAR_WIDTH: f32 = 280.0;
const SIDEBAR_MIN: f32 = 240.0;
const CONTENT_MIN: f32 = 420.0;

pub fn splits() -> Splits {
    Splits {
        outer: SplitState::fixed(Axis::Horizontal, SIDEBAR_WIDTH, SIDEBAR_MIN, CONTENT_MIN),
        center: SplitState::ratio(Axis::Vertical, 0.58, 140.0, 160.0),
        bottom: SplitState::ratio(Axis::Horizontal, 0.38, 260.0, 260.0),
    }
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
        let content = match (&self.repo, self.view, &self.compare) {
            (None, ..) => CONTENT_MIN,
            (_, View::Compare, Some(compare)) => compare.read(cx).min_width(),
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
                .start_screen(window, cx)
                .inspect_as("start screen")
                .into_any_element();
        }
        let branches = self.left_pane(window, cx);
        if self.changes.mode.in_work() {
            let right = fade_in("right-editor", self.editor_area(window, cx));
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
                    "center-log".to_string(),
                )
            }
        };
        let right = div()
            .size_full()
            .flex()
            .flex_col()
            .children(self.view_controls(window, cx).map(|controls| {
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .p(px(space::ITEM_X))
                    .border_b_1()
                    .border_color(palette().line)
                    .child(controls)
            }))
            .child(div().flex_1().min_h_0().child(fade_in(key, center)));
        split("outer-split", &self.splits.outer, branches, right).into_any_element()
    }
}
