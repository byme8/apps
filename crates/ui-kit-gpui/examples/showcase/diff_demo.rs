use gpui::{AnyElement, App, Context, Entity, Window, div, prelude::*, px};
use ui_kit_gpui::diff_view::{DiffMode, DiffView, Side};
use ui_kit_gpui::theme::palette;
use ui_kit_gpui::widgets::button;

use crate::Showcase;
use crate::page::{block, caption, page};

#[path = "diff_demo_data.rs"]
mod data;

use data::{NEW, OLD, big_pair, spans_for};

const SEARCH: &str = "value_4242";

#[derive(Default)]
pub struct Demo {
    split: Option<Entity<DiffView>>,
    unified: Option<Entity<DiffView>>,
    added: Option<Entity<DiffView>>,
    big: Option<Entity<DiffView>>,
    searching: bool,
    collapsed: bool,
}

fn make(old: &str, new: &str, mode: DiffMode, cx: &mut App) -> Entity<DiffView> {
    let (old_lines, new_lines): (Vec<&str>, Vec<&str>) =
        (old.lines().collect(), new.lines().collect());
    let (old_spans, new_spans) = (spans_for(&old_lines), spans_for(&new_lines));
    cx.new(|cx| {
        let mut view = DiffView::new(cx);
        view.set_texts(old, new, cx);
        view.set_spans(Side::Old, old_spans, cx);
        view.set_spans(Side::New, new_spans, cx);
        view.set_mode(mode, cx);
        view
    })
}

fn big_view(cx: &mut App) -> Entity<DiffView> {
    let (old, new) = big_pair();
    make(&old, &new, DiffMode::SideBySide, cx)
}

fn frame(view: &Entity<DiffView>, height: f32) -> impl IntoElement {
    let p = palette();
    div()
        .w_full()
        .h(px(height))
        .border_1()
        .border_color(p.line)
        .overflow_hidden()
        .child(view.clone())
}

fn with_big(
    this: &mut Showcase,
    cx: &mut Context<Showcase>,
    f: impl FnOnce(&mut DiffView, &mut Context<DiffView>),
) {
    if let Some(big) = this.diff.big.clone() {
        big.update(cx, f);
    }
}

fn control(
    id: &'static str,
    label: &'static str,
    cx: &mut Context<Showcase>,
    act: impl Fn(&mut Showcase, &mut Context<Showcase>) + 'static,
) -> AnyElement {
    button(id, label, true)
        .on_click(cx.listener(move |this, _, _, cx| {
            act(this, cx);
            cx.notify();
        }))
        .into_any_element()
}

pub fn page_view(view: &mut Showcase, _: &mut Window, cx: &mut Context<Showcase>) -> AnyElement {
    let demo = &mut view.diff;
    let split = demo
        .split
        .get_or_insert_with(|| make(OLD, NEW, DiffMode::SideBySide, cx))
        .clone();
    let unified = demo
        .unified
        .get_or_insert_with(|| make(OLD, NEW, DiffMode::Unified, cx))
        .clone();
    let new_file = demo
        .added
        .get_or_insert_with(|| make("", NEW, DiffMode::SideBySide, cx))
        .clone();
    if demo.big.is_none() {
        demo.big = Some(big_view(cx));
        demo.collapsed = true;
    }
    let big = demo.big.clone().expect("created above");
    let (added, removed) = big.read(cx).counts();
    let found = big.read(cx).match_count();
    let at = big.read(cx).current_match().map_or(0, |i| i + 1);
    let unified_on = big.read(cx).mode() == DiffMode::Unified;
    let controls = div()
        .flex()
        .flex_wrap()
        .gap(px(8.0))
        .child(control(
            "diff-mode",
            if unified_on {
                "Side by side"
            } else {
                "Unified"
            },
            cx,
            move |this, cx| {
                let mode = if unified_on {
                    DiffMode::SideBySide
                } else {
                    DiffMode::Unified
                };
                with_big(this, cx, |d, cx| d.set_mode(mode, cx));
            },
        ))
        .child(control("diff-prev", "Previous change", cx, |this, cx| {
            with_big(this, cx, |d, cx| {
                d.prev_change(cx);
            })
        }))
        .child(control("diff-next", "Next change", cx, |this, cx| {
            with_big(this, cx, |d, cx| {
                d.next_change(cx);
            })
        }))
        .child(control(
            "diff-search",
            "Search value_4242",
            cx,
            |this, cx| {
                this.diff.searching = !this.diff.searching;
                let query = if this.diff.searching { SEARCH } else { "" };
                with_big(this, cx, |d, cx| {
                    d.set_query(query, cx);
                    d.next_match(cx);
                });
            },
        ))
        .child(control("diff-match", "Next match", cx, |this, cx| {
            with_big(this, cx, |d, cx| {
                d.next_match(cx);
            })
        }))
        .child(control(
            "diff-collapse",
            "Collapse unchanged",
            cx,
            |this, cx| {
                this.diff.collapsed = !this.diff.collapsed;
                let collapsed = this.diff.collapsed;
                with_big(this, cx, |d, cx| d.set_collapse(collapsed, cx));
            },
        ));
    let summary = format!("{added} added, {removed} removed; search: {at} of {found}");
    page(
        "Diff view",
        "Read-only, virtualized line diff with intra-line highlights, syntax spans, folds and search.",
    )
    .child(block("Side by side", Some("Changed words get a stronger fill"), frame(&split, 300.0)))
    .child(block("Unified", None, frame(&unified, 330.0)))
    .child(block(
        "Added file",
        Some("Side by side, drawn unified because the whole file is new"),
        frame(&new_file, 150.0),
    ))
    .child(block(
        "50 000-line file",
        Some("Scattered edits; unchanged runs collapse to 3 lines of context"),
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(controls)
            .child(caption(summary))
            .child(frame(&big, 460.0)),
    ))
    .into_any_element()
}
