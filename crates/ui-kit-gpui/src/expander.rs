use std::rc::Rc;

use gpui::{
    AnyElement, App, Axis, ClickEvent, Div, ElementId, Role, ScrollHandle, SharedString, Stateful,
    Window, div, prelude::*, px,
};

use crate::focus::{self, Kind};
use crate::icons;
use crate::scrollbar::scrollbar;
use crate::split::{SplitSize, SplitState, split};
use crate::table::SECTION_COUNT_GAP;
use crate::theme::{self, palette, radius, space, stroke, text};
use crate::widgets::tip;

pub const EXPANDER_HEADER_HEIGHT: f32 = 32.0;
const TOGGLE_HEIGHT: f32 = 24.0;
const TOGGLE_GAP: f32 = 4.0;

type Toggle = Rc<dyn Fn(usize, &mut Window, &mut App)>;

pub struct ExpanderSize {
    pub height: SplitSize,
    pub min: f32,
}

#[derive(Clone)]
pub struct ExpanderState {
    splits: Rc<[SplitState]>,
    mins: Rc<[f32]>,
    scroll: ScrollHandle,
}

impl ExpanderState {
    pub fn new(sizes: &[ExpanderSize]) -> Self {
        let above_last = &sizes[..sizes.len().saturating_sub(1)];
        Self {
            splits: above_last
                .iter()
                .map(|s| SplitState::new(Axis::Vertical, s.height, s.min, EXPANDER_HEADER_HEIGHT))
                .collect(),
            mins: sizes.iter().map(|s| s.min).collect(),
            scroll: ScrollHandle::new(),
        }
    }

    pub fn sizes(&self) -> Vec<SplitSize> {
        self.splits.iter().map(SplitState::size).collect()
    }

    pub fn set_sizes(&self, sizes: &[SplitSize]) {
        for (split, size) in self.splits.iter().zip(sizes) {
            split.set_size(*size);
        }
    }
}

pub enum ExpanderHeading {
    Title {
        name: SharedString,
        count: SharedString,
    },
    Custom {
        name: SharedString,
        content: AnyElement,
    },
}

pub struct Expander {
    pub heading: ExpanderHeading,
    pub trail: Option<AnyElement>,
    pub body: Option<AnyElement>,
}

struct Rest {
    element: AnyElement,
    open: bool,
    min: f32,
}

fn toggle(i: usize, name: &SharedString, open: bool, on_toggle: Toggle) -> Stateful<Div> {
    let p = palette();
    let mark = if open {
        icons::chevron_down(p.text_dim)
    } else {
        icons::chevron(p.text_dim)
    };
    let base = div()
        .id(("expander-toggle", i))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(TOGGLE_GAP))
        .h(px(TOGGLE_HEIGHT))
        .px(px(TOGGLE_GAP))
        .rounded(px(radius::BUTTON))
        .cursor_pointer()
        .hover(move |s| s.bg(p.control_hover))
        .active(move |s| s.bg(p.control_active))
        .role(Role::Button)
        .aria_label(name.clone())
        .aria_expanded(open)
        .hoverable_tooltip(tip(format!(
            "{} {name}",
            if open { "Close" } else { "Open" }
        )))
        .child(mark);
    focus::control(base, Kind::Button, true, radius::BUTTON, 0.0)
        .on_click(move |_: &ClickEvent, window, cx| on_toggle(i, window, cx))
}

fn header(
    i: usize,
    heading: ExpanderHeading,
    trail: Option<AnyElement>,
    open: bool,
    on_toggle: Toggle,
) -> Div {
    let p = palette();
    let row = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(TOGGLE_GAP))
        .w_full()
        .h(px(EXPANDER_HEADER_HEIGHT))
        .px(px(TOGGLE_GAP))
        .border_b_1()
        .border_color(p.line);
    let row = match heading {
        ExpanderHeading::Title { name, count } => row.child(
            toggle(i, &name, open, on_toggle)
                .flex_shrink(1.0)
                .child(
                    div()
                        .flex_none()
                        .text_size(px(text::BODY))
                        .font_weight(theme::STRONG)
                        .text_color(p.text_strong)
                        .child(name),
                )
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .ml(px(SECTION_COUNT_GAP - TOGGLE_GAP))
                        .text_size(px(text::SMALL))
                        .text_color(p.text_dim)
                        .child(count),
                ),
        ),
        ExpanderHeading::Custom { name, content } => row
            .child(toggle(i, &name, open, on_toggle))
            .child(div().flex().flex_1().min_w_0().child(content)),
    };
    row.when_some(trail, |row, trail| {
        row.child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .justify_end()
                .pr(px(space::ITEM_X - TOGGLE_GAP))
                .child(trail),
        )
    })
}

fn section(header: Div, body: AnyElement) -> Div {
    div()
        .flex()
        .flex_col()
        .size_full()
        .child(header)
        .child(div().flex_1().min_h_0().overflow_hidden().child(body))
}

fn level(
    i: usize,
    state: &ExpanderState,
    header: Div,
    body: Option<AnyElement>,
    rest: Option<Rest>,
) -> Rest {
    let id = ("expander-level", i);
    let below = rest.as_ref().map_or(0.0, |r| r.min);
    let own = if body.is_some() {
        state.mins[i]
    } else {
        EXPANDER_HEADER_HEIGHT
    };
    let open = body.is_some() || rest.as_ref().is_some_and(|r| r.open);
    let column = || {
        div()
            .id(id)
            .flex()
            .flex_col()
            .w_full()
            .min_h_0()
            .when(open, |d| d.h_full())
    };
    let (element, line) = match (body, rest) {
        (Some(body), Some(rest)) if rest.open => {
            let heights = &state.splits[i];
            heights.set_min_second(rest.min);
            (
                split(id, heights, section(header, body), rest.element).into_any_element(),
                stroke::HAIRLINE,
            )
        }
        (Some(body), rest) => {
            let shown = div().flex_1().min_h_0().child(section(header, body));
            let rest = rest.map(|r| {
                div()
                    .flex_none()
                    .border_t_1()
                    .border_color(palette().line)
                    .child(r.element)
            });
            (
                column().child(shown).children(rest).into_any_element(),
                stroke::HAIRLINE,
            )
        }
        (None, rest) => {
            let rest = rest.map(|r| match r.open {
                true => div().flex_1().min_h_0().child(r.element),
                false => div().flex_none().child(r.element),
            });
            (
                column().child(header).children(rest).into_any_element(),
                0.0,
            )
        }
    };
    Rest {
        element,
        open,
        min: own + below + line,
    }
}

pub fn expander_stack(
    id: impl Into<ElementId>,
    state: &ExpanderState,
    sections: Vec<Expander>,
    on_toggle: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let on_toggle: Toggle = Rc::new(on_toggle);
    let mut rest: Option<Rest> = None;
    for (i, s) in sections.into_iter().enumerate().rev() {
        let head = header(i, s.heading, s.trail, s.body.is_some(), on_toggle.clone());
        rest = Some(level(i, state, head, s.body, rest));
    }
    let min = rest.as_ref().map_or(0.0, |r| r.min);
    div()
        .id(id.into())
        .relative()
        .size_full()
        .child(
            div()
                .id("expander-scroll")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&state.scroll)
                .child(
                    div()
                        .h_full()
                        .min_h(px(min))
                        .children(rest.map(|r| r.element)),
                ),
        )
        .child(scrollbar("expander-bar", state.scroll.clone()))
}
