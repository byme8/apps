use gpui::{AnyElement, Axis, Context, Div, Entity, Focusable, Window, div, prelude::*, px};
use ui_kit_gpui::focus::{TAB_ORDER_CONTEXT, focus_home, tab_order};
use ui_kit_gpui::split::{SplitSize, SplitState, split};
use ui_kit_gpui::text_field::Copy;
use ui_kit_gpui::theme::{self, palette, space, text};
use ui_kit_gpui::widgets::{labelled, primary_button, tip};
use ui_kit_gpui::{chrome, inspect};

use super::Shell;
use crate::ui::cite::OpenCite;
use crate::ui::new_thread::{NEW_THREAD_TIP, OpenNewThread};
use crate::ui::pane::Pane;
use crate::ui::settings::{self, OpenSettings};
use crate::ui::tabs::keys::with_keys;

const SIDEBAR_WIDTH: f32 = 256.0;
const SIDEBAR_MIN: f32 = 208.0;
const CONTENT_MIN: f32 = 360.0;
const SIDEBAR_FROM: f32 = 640.0;
const MOVED: f32 = 0.5;

pub fn split_state(saved: Option<f32>) -> SplitState {
    let state = SplitState::fixed(Axis::Horizontal, SIDEBAR_WIDTH, SIDEBAR_MIN, CONTENT_MIN);
    if let Some(width) = saved {
        state.set_size(SplitSize::Fixed(width.max(SIDEBAR_MIN)));
    }
    state
}

fn column() -> Div {
    div().size_full().min_w_0().flex().flex_col()
}

fn filling(content: impl IntoElement) -> Div {
    div().flex_1().w_full().min_h_0().child(content)
}

impl Shell {
    fn copy_selected(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        match self.shown_pane().cloned() {
            Some(pane) => pane.update(cx, |pane, cx| pane.copy_selected(cx)),
            None => cx.propagate(),
        }
    }

    fn open_cite(&mut self, _: &OpenCite, window: &mut Window, cx: &mut Context<Self>) {
        match self.shown_pane().cloned() {
            Some(pane) => pane.update(cx, |pane, cx| pane.open_cite(window, cx)),
            None => cx.propagate(),
        }
    }

    fn unknown_agent(&self) -> Option<&str> {
        let record = self.store.thread(self.active?)?;
        self.is_unknown(record).then_some(record.harness.as_str())
    }

    pub(super) fn shown_pane(&self) -> Option<&Entity<Pane>> {
        self.active_pane()
            .filter(|_| self.unknown_agent().is_none())
    }

    fn keep_width(&mut self, cx: &mut Context<Self>) {
        let SplitSize::Fixed(width) = self.split.size() else {
            return;
        };
        let saved = self.store.saved().sidebar_width;
        let has_moved = (width - saved.unwrap_or(SIDEBAR_WIDTH)).abs() > MOVED;
        if has_moved && !self.split.dragging() {
            self.store
                .change(cx, |saved| saved.sidebar_width = Some(width));
        }
    }

    fn without_pane(&self, cx: &mut Context<Self>) -> AnyElement {
        let area = div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p(px(space::CARD_PAD))
            .track_focus(&self.focus);
        if let Some(agent) = self.unknown_agent() {
            let why = format!("This version of Harness does not know the agent {agent}.");
            return area
                .text_color(palette().text_dim)
                .child(why)
                .into_any_element();
        }
        if self.active.is_some() || !self.store.is_listed() {
            return area.into_any_element();
        }
        let start = primary_button("empty-new-thread", "New thread", palette().primary, true);
        let start = labelled(start, "New thread")
            .tooltip(tip(NEW_THREAD_TIP))
            .on_click(cx.listener(|shell, _, window, cx| shell.ask_for_thread(window, cx)));
        area.child(start).into_any_element()
    }

    fn threads_side(&self, top: impl IntoElement, cx: &mut Context<Self>) -> Div {
        let shown = match self.shown_pane() {
            Some(pane) => pane.clone().into_any_element(),
            None => self.without_pane(cx),
        };
        column()
            .bg(palette().canvas)
            .child(top)
            .children(self.thread_header(cx))
            .child(filling(shown))
    }

    fn columns(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let note = self.note_line(cx);
        if window.viewport_size().width < px(SIDEBAR_FROM) {
            if self.sidebar.focus_handle(cx).is_focused(window) {
                self.focus_message_soon(window, cx);
            }
            let top = div()
                .flex_none()
                .w_full()
                .child(self.top_row(true, window, cx))
                .children(note);
            return self
                .threads_side(top, cx)
                .children(self.sidebar.read(cx).name_dialog())
                .into_any_element();
        }
        self.keep_width(cx);
        let side = column()
            .bg(palette().sidebar)
            .child(self.sidebar_head())
            .children(note)
            .child(filling(self.sidebar.clone()))
            .child(self.sidebar_foot(cx));
        let top = self.top_row(false, window, cx);
        let threads = self.threads_side(top, cx);
        split("shell-split", &self.split, side, threads).into_any_element()
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        inspect::begin_frame(false, cx);
        let p = palette();
        self.leave_hidden_pane(window, cx);
        let columns = self.columns(window, cx);
        let pane = self.shown_pane().cloned();
        let layers: Vec<AnyElement> = pane.as_ref().map_or_else(Vec::new, |pane| {
            pane.update(cx, |pane, cx| pane.layers(window, cx))
        });
        let dialog = self.dialog.as_ref().map(|dialog| dialog.element());
        let is_live = dialog.is_none();
        let shell = cx.entity();
        let root = div()
            .id("shell")
            .key_context(TAB_ORDER_CONTEXT)
            .on_action(move |_: &OpenSettings, _, cx| settings::open(&shell, cx))
            .on_action(cx.listener(|shell, _: &OpenNewThread, window, cx| {
                shell.ask_for_thread(window, cx);
            }))
            .on_action(cx.listener(Self::open_cite))
            .on_action(cx.listener(Self::copy_selected))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(p.canvas)
            .font_family(theme::fonts(cx).body.clone())
            .text_size(px(text::BODY))
            .line_height(px(text::LINE_BODY))
            .text_color(p.text)
            .child(filling(columns))
            .children(layers)
            .children(dialog)
            .child(chrome::window_edges(window));
        let home = pane.map_or_else(|| self.focus.clone(), |pane| pane.focus_handle(cx));
        focus_home(tab_order(with_keys(root, &self.bar, is_live)), &home)
    }
}
