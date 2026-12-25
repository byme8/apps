use gpui::{
    AnyElement, Axis, Context, Div, Entity, Focusable, MouseButton, MouseDownEvent, Window, div,
    prelude::*, px,
};
use ui_kit_gpui::focus::{TAB_ORDER_CONTEXT, focus_home, tab_order};
use ui_kit_gpui::split::{SplitSize, SplitState, split};
use ui_kit_gpui::text_field::{Cancel, Copy};
use ui_kit_gpui::theme::{self, palette, space, text};
use ui_kit_gpui::widgets::{labelled, primary_button, tip};
use ui_kit_gpui::{chrome, inspect};

use super::Shell;
use crate::ui::cite::OpenCite;
use crate::ui::details::ToggleDetails;
use crate::ui::details::place::{self, Place};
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
            .on_click(cx.listener(|shell, _, window, cx| shell.start_here(window, cx)));
        area.child(start).into_any_element()
    }

    fn room(&self, window: &Window) -> f32 {
        let width = f32::from(window.viewport_size().width);
        match self.split.size() {
            SplitSize::Fixed(sidebar) if width >= SIDEBAR_FROM => width - sidebar,
            _ => width,
        }
    }

    pub(super) fn toggle_details(&mut self, window: &Window, cx: &mut Context<Self>) {
        if place::fits(self.room(window)) {
            self.store
                .change(cx, |saved| saved.hides_details = !saved.hides_details);
        } else {
            self.details_over = !self.details_over;
        }
        self.details.update(cx, |details, _| details.expire());
        self.refresh(cx);
    }

    fn close_details_over(&mut self, cx: &mut Context<Self>) {
        self.details_over = false;
        cx.notify();
    }

    fn with_details(&mut self, pane: AnyElement, window: &Window, cx: &mut Context<Self>) -> Div {
        let room = self.room(window);
        self.details_over &= !place::fits(room);
        let is_hidden = self.store.saved().hides_details;
        let place = place::place(room, is_hidden, self.details_over);
        let away = cx.listener(|shell, _: &MouseDownEvent, _, cx| shell.close_details_over(cx));
        let behind = div()
            .id("details-behind")
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(MouseButton::Left, away);
        let card = div()
            .absolute()
            .top(px(place::GAP))
            .right(px(place::GAP))
            .child(self.details.clone());
        let taken = place::WIDTH + place::GAP + place::CLEARANCE - space::GUTTER;
        div()
            .relative()
            .size_full()
            .when(place == Place::Beside, |d| d.pr(px(taken)))
            .child(pane)
            .when(place == Place::Over, |d| d.child(behind))
            .when(place != Place::Hidden, |d| d.child(card))
    }

    fn threads_side(
        &mut self,
        top: impl IntoElement,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let shown = match self.shown_pane().cloned() {
            Some(pane) => self
                .with_details(pane.into_any_element(), window, cx)
                .into_any_element(),
            None => self.without_pane(cx),
        };
        column()
            .bg(palette().canvas)
            .child(top)
            .child(filling(self.with_terminal(shown, cx)))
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
                .threads_side(top, window, cx)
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
        let threads = self.threads_side(top, window, cx);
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
                shell.start_here(window, cx);
            }))
            .on_action(cx.listener(|shell, _: &ToggleDetails, window, cx| {
                shell.toggle_details(window, cx);
            }))
            .when(self.details_over, |d| {
                d.capture_action(cx.listener(|shell, _: &Cancel, _, cx| {
                    shell.close_details_over(cx);
                    cx.stop_propagation();
                }))
            })
            .when(is_live, |d| d.on_action(cx.listener(Self::toggle_terminal)))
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
