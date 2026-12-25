use gpui::{AnyElement, App, Context, Div, FocusHandle, Role, ScrollHandle, Window, div, px};
use gpui::{SharedString, prelude::*};
use ui_kit_gpui::scrollbar::scroll_area;
use ui_kit_gpui::snapshot;
use ui_kit_gpui::theme::{palette, space, text};
use ui_kit_gpui::widgets::labelled_as;

use super::agents::{Choice, Line, Shown};
use super::row::{self, ROW_HEIGHT};
use super::{Pane, Side};

const ROW_GAP: f32 = 2.0;
const LIST_PAD_TOP: f32 = 10.0;
const NO_MATCH: &str = "No models found";

pub struct Column {
    pub focus: FocusHandle,
    pub cursor: Option<Choice>,
    scroll: ScrollHandle,
    is_settled: bool,
}

pub struct Shape<'a> {
    pub side: Side,
    pub label: &'a str,
    pub is_searched: bool,
    pub is_lit: bool,
    pub blocked: Option<&'a str>,
}

fn pickable<'l, 'a>(lines: &'l [Line<'a>]) -> Vec<(usize, &'l Shown<'a>)> {
    let shown = lines
        .iter()
        .enumerate()
        .filter_map(|(at, line)| match line {
            Line::Value(shown) if !shown.is_blocked => Some((at, shown)),
            Line::Value(_) | Line::Agent(_) | Line::Blocked(_) | Line::Group(_) => None,
        });
    shown.collect()
}

pub fn numbered(lines: &[Line], number: usize) -> Option<Choice> {
    let shown = pickable(lines);
    shown.get(number).map(|(_, shown)| shown.choice.clone())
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

    pub fn settle(&mut self, lines: &[Line], window: &Window) {
        if self.is_settled || lines.is_empty() {
            return;
        }
        self.is_settled = self.scroll.bounds().size.height > px(0.0);
        if self.is_settled {
            self.reveal(lines, false);
        } else {
            window.request_animation_frame();
        }
    }

    fn at(&self, shown: &[(usize, &Shown)], is_searched: bool) -> Option<usize> {
        let cursor = self.cursor.as_ref();
        let kept =
            cursor.and_then(|cursor| shown.iter().position(|(_, shown)| shown.choice == *cursor));
        let current = || shown.iter().position(|(_, shown)| shown.is_current);
        let current = kept.or_else(|| (!is_searched).then(current).flatten());
        current.or_else(|| (!shown.is_empty()).then_some(0))
    }

    pub fn lit(&self, lines: &[Line], is_searched: bool) -> Option<Choice> {
        let shown = pickable(lines);
        let at = self.at(&shown, is_searched)?;
        shown.get(at).map(|(_, shown)| shown.choice.clone())
    }

    pub fn reveal(&self, lines: &[Line], is_searched: bool) {
        let shown = pickable(lines);
        if let Some(at) = self.at(&shown, is_searched) {
            self.scroll.scroll_to_item(shown[at].0);
        }
    }

    pub fn step(&mut self, lines: &[Line], is_searched: bool, by: isize) {
        let shown = pickable(lines);
        let Some(at) = self.at(&shown, is_searched) else {
            return;
        };
        let to = at.saturating_add_signed(by).min(shown.len() - 1);
        self.cursor = Some(shown[to].1.choice.clone());
        self.reveal(lines, is_searched);
    }

    pub fn render(&self, shape: &Shape, lines: &[Line], cx: &mut Context<Pane>) -> Div {
        let shown = pickable(lines);
        let lit = self.at(&shown, shape.is_searched).map(|at| shown[at].0);
        let lit = lit.filter(|_| shape.is_lit);
        let rows: Vec<AnyElement> = lines
            .iter()
            .enumerate()
            .map(|(at, line)| match line {
                Line::Agent(name) => row::agent(name, at == 0).into_any_element(),
                Line::Blocked(reason) => row::blocked(reason).into_any_element(),
                Line::Group(name) => row::heading(name).into_any_element(),
                Line::Value(shown) => {
                    let is_lit = lit == Some(at);
                    row::row(shape.side, at, shown, is_lit, shape.blocked, cx).into_any_element()
                }
            })
            .collect();
        let is_empty = rows.is_empty();
        let name = match shape.side {
            Side::Models => "options-models",
            Side::Effort => "options-effort",
        };
        let label = SharedString::from(shape.label.to_string());
        let list = labelled_as(div().id(name), Role::ListBox, label)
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
