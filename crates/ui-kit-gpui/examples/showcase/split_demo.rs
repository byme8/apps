use gpui::{AnyElement, Axis, Context, Window, div, prelude::*, px};
use ui_kit_gpui::split::{SplitSize, SplitState, split};
use ui_kit_gpui::theme::palette;

use crate::Showcase;
use crate::page::page;

pub struct Demo {
    outer: SplitState,
    inner: SplitState,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            outer: SplitState::fixed(Axis::Horizontal, 220.0, 140.0, 240.0),
            inner: SplitState::ratio(Axis::Vertical, 0.55, 80.0, 80.0),
        }
    }
}

fn placeholder(title: &str, lines: usize) -> impl IntoElement {
    let p = palette();
    let mut col = div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .p(px(12.0))
        .text_color(p.text);
    col = col.child(div().text_color(p.text_strong).child(title.to_string()));
    for i in 0..lines {
        col = col.child(
            div()
                .text_color(p.text_dim)
                .child(format!("Placeholder row {}", i + 1)),
        );
    }
    col
}

fn describe(s: SplitSize) -> String {
    match s {
        SplitSize::Ratio(r) => format!("ratio {r:.3}"),
        SplitSize::Fixed(v) => format!("{v} px"),
    }
}

pub fn page_view(s: &mut Showcase, _: &mut Window, _: &mut Context<Showcase>) -> AnyElement {
    let p = palette();
    let (outer, inner) = (s.split.outer.clone(), s.split.inner.clone());
    let status = format!(
        "Left pane {} | right top {}",
        describe(outer.size()),
        describe(inner.size())
    );
    let panes = split(
        "split-outer",
        &outer,
        placeholder("Branches", 12),
        split(
            "split-inner",
            &inner,
            placeholder("Commits", 20),
            placeholder("Details", 6),
        ),
    );
    page(
        "Split pane",
        "Drag the divider to resize; double-click it to reset. Panes keep their minimum sizes.",
    )
    .child(div().text_color(p.text_dim).child(status))
    .child(
        div()
            .h(px(420.0))
            .border_1()
            .border_color(p.line)
            .bg(p.panel)
            .child(panes),
    )
    .into_any_element()
}
