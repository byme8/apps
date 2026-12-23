use gpui::{
    AnyElement, App, Context, Div, FocusHandle, Role, ScrollHandle, Stateful, Window, div,
    prelude::*, px,
};
use ui_kit_gpui::scrollbar::scroll_area;
use ui_kit_gpui::theme::{self, palette, radius, space, text};
use ui_kit_gpui::widgets::{keycap, labelled_as, tip};
use ui_kit_gpui::{icons, snapshot};

use super::keys::shortcut;
use super::offer::{Line, is_current, lines, values};
use super::{Pane, Side};
use crate::server::event::{ConfigOption, NamedValue};

pub const ROW_HEIGHT: f32 = 32.0;
const ROW_LINE: f32 = 19.25;
const LIT_ALPHA: f32 = 0.09;
const ROW_GAP: f32 = 2.0;
const LIST_PAD_TOP: f32 = 10.0;
const NO_MATCH: &str = "No models found";

pub struct Column {
    pub focus: FocusHandle,
    pub cursor: Option<String>,
    scroll: ScrollHandle,
    is_settled: bool,
}

impl Column {
    pub fn new(cx: &App) -> Self {
        Self {
            focus: cx.focus_handle().tab_stop(true),
            cursor: None,
            scroll: ScrollHandle::new(),
            is_settled: false,
        }
    }

    pub fn settle(&mut self, option: Option<&ConfigOption>, window: &Window) {
        let Some(option) = option.filter(|_| !self.is_settled) else {
            return;
        };
        self.is_settled = self.scroll.bounds().size.height > px(0.0);
        if self.is_settled {
            self.reveal(option, "");
        } else {
            window.request_animation_frame();
        }
    }

    fn at(&self, option: &ConfigOption, shown: &[&NamedValue], query: &str) -> Option<usize> {
        let cursor = self.cursor.as_ref();
        let kept = cursor.and_then(|cursor| shown.iter().position(|named| named.value == *cursor));
        let current = || shown.iter().position(|named| is_current(option, named));
        let current = kept.or_else(|| query.is_empty().then(current).flatten());
        current.or_else(|| (!shown.is_empty()).then_some(0))
    }

    pub fn lit(&self, option: &ConfigOption, query: &str) -> Option<String> {
        let shown = values(&lines(option, query));
        let at = self.at(option, &shown, query)?;
        shown.get(at).map(|named| named.value.clone())
    }

    pub fn reveal(&self, option: &ConfigOption, query: &str) {
        let shown = lines(option, query);
        let Some(lit) = self.at(option, &values(&shown), query) else {
            return;
        };
        let line = shown
            .iter()
            .position(|line| matches!(line, Line::Value(at, _) if *at == lit));
        if let Some(line) = line {
            self.scroll.scroll_to_item(line);
        }
    }

    pub fn step(&mut self, option: Option<&ConfigOption>, query: &str, by: isize) {
        let Some(option) = option else {
            return;
        };
        let shown = values(&lines(option, query));
        let Some(at) = self.at(option, &shown, query) else {
            return;
        };
        let to = at.saturating_add_signed(by).min(shown.len() - 1);
        self.cursor = Some(shown[to].value.clone());
        self.reveal(option, query);
    }

    pub fn render(
        &self,
        side: Side,
        option: &ConfigOption,
        query: &str,
        is_lit: bool,
        cx: &mut Context<Pane>,
    ) -> Div {
        let shown = lines(option, query);
        let lit = self.at(option, &values(&shown), query);
        let lit = lit.filter(|_| is_lit);
        let rows: Vec<AnyElement> = shown
            .iter()
            .map(|line| match line {
                Line::Group(name) => heading(name).into_any_element(),
                Line::Value(at, named) => {
                    let marks = Marks {
                        is_current: is_current(option, named),
                        is_lit: lit == Some(*at),
                    };
                    row(side, *at, named, marks, cx).into_any_element()
                }
            })
            .collect();
        let is_empty = rows.is_empty();
        let name = match side {
            Side::Models => "options-models",
            Side::Effort => "options-effort",
        };
        let list = labelled_as(div().id(name), Role::ListBox, option.name.clone())
            .track_focus(&self.focus)
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(ROW_GAP))
            .px(px(space::INSET_PAD))
            .pt(px(LIST_PAD_TOP))
            .pb(px(space::ITEM_Y))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(rows)
            .when(is_empty, |list| list.child(no_match()));
        scroll_area(name, self.scroll.clone(), list)
    }
}

struct Marks {
    is_current: bool,
    is_lit: bool,
}

fn no_match() -> Div {
    div()
        .flex_none()
        .h(px(ROW_HEIGHT))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(text::READING))
        .text_color(palette().text_dim)
        .children(snapshot::tag(format!("note \"{NO_MATCH}\"")))
        .relative()
        .child(NO_MATCH)
}

fn heading(name: &str) -> Div {
    div()
        .flex_none()
        .px(px(space::ITEM_X))
        .pt(px(space::ITEM_Y))
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .text_color(palette().text_dim)
        .truncate()
        .child(name.to_string())
}

fn row(
    side: Side,
    at: usize,
    named: &NamedValue,
    marks: Marks,
    cx: &mut Context<Pane>,
) -> Stateful<Div> {
    let p = palette();
    let Marks { is_current, is_lit } = marks;
    let (kind, id, check) = match side {
        Side::Models => ("model", "options-model", p.text_dim),
        Side::Effort => ("effort", "options-level", p.text_strong),
    };
    let checked = if is_current { " checked" } else { "" };
    let lit = if is_lit { " selected" } else { "" };
    let tag = snapshot::tag(format!("{kind} \"{}\"{checked}{lit}", named.name));
    let value = named.value.clone();
    let name = div().min_w_0().truncate().child(named.name.clone());
    let check = is_current.then(|| icons::check(check));
    let keys = match side {
        Side::Models => shortcut(at),
        Side::Effort => None,
    };
    let lit_fill = theme::tint(p.text, LIT_ALPHA);
    let space_between = div().flex_1();
    let row = labelled_as(div().id((id, at)), Role::ListBoxOption, named.name.clone())
        .aria_selected(is_current)
        .when(is_lit, |row| row.aria_active_descendant())
        .when_some(keys.as_ref(), |row, keys| {
            row.aria_keyshortcuts(keys.spoken.clone())
        })
        .relative()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(space::ITEM_X))
        .h(px(ROW_HEIGHT))
        .px(px(space::ITEM_X))
        .rounded(px(radius::MARK))
        .text_size(px(text::READING))
        .line_height(px(ROW_LINE))
        .cursor_pointer()
        .hover(move |s| s.bg(lit_fill))
        .active(move |s| s.bg(p.control_active))
        .when(is_lit, |row| row.bg(lit_fill))
        .children(tag)
        .child(name)
        .on_click(cx.listener(move |pane, _, window, cx| {
            pane.pick_value(side, value.clone(), window, cx);
        }));
    let row = match side {
        Side::Models => row.children(check).child(space_between),
        Side::Effort => row.child(space_between).children(check),
    };
    row.children(keys.map(|keys| keycap(keys.drawn)))
        .when_some(named.description.clone(), |row, about| {
            row.tooltip(tip(about))
        })
}
