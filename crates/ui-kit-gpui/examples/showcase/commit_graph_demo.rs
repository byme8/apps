mod sim;

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnyElement, Context, ListAlignment, ListState, SharedString, WeakEntity, Window, div, list,
    prelude::*, px,
};
use ui_kit_gpui::columns::ROW_HEIGHT;
use ui_kit_gpui::commit_graph::{CommitGraph, commit_graph_row};
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::theme::{self, palette, radius, space, text};

use crate::Showcase;
use crate::page::{block, page};

const LARGE_COUNT: usize = 200_000;
const LARGE_LANE_CAP: usize = 16;
const LIST_HEIGHT: f32 = 420.0;

struct Loaded {
    graph: CommitGraph<u32>,
    subjects: Vec<SharedString>,
    labels: Vec<Option<SharedString>>,
    head: Option<usize>,
    layout_ms: f64,
}

impl Loaded {
    fn new(history: sim::History, lane_cap: usize) -> Loaded {
        let n = history.parents.len();
        let row_of = |id: u32| n - 1 - id as usize;
        let mut labels = vec![None; n];
        for (id, name) in history.labels() {
            labels[row_of(id)] = Some(name.into());
        }
        let head = history.head_of("main").map(row_of);
        let started = Instant::now();
        let mut graph = CommitGraph::with_lane_cap(lane_cap);
        let order: Vec<u32> = (0..n as u32).rev().collect();
        for chunk in order.chunks(4096) {
            graph.extend(
                chunk
                    .iter()
                    .map(|&id| (id, history.parents[id as usize].iter().copied())),
            );
        }
        let layout_ms = started.elapsed().as_secs_f64() * 1000.0;
        let subjects = history
            .subjects
            .into_iter()
            .rev()
            .map(SharedString::from)
            .collect();
        Loaded {
            graph,
            subjects,
            labels,
            head,
            layout_ms,
        }
    }

    fn summary(&self) -> String {
        let n = self.graph.len();
        format!(
            "{n} commits, {} lane columns, layout {:.1} ms ({:.0} ns a commit)",
            self.graph.width(),
            self.layout_ms,
            self.layout_ms * 1e6 / n.max(1) as f64
        )
    }
}

pub struct Demo {
    small: Option<Rc<Loaded>>,
    large: Option<Rc<Loaded>>,
    small_list: ListState,
    large_list: ListState,
    selected: Option<(bool, usize)>,
}

impl Default for Demo {
    fn default() -> Self {
        Demo {
            small: None,
            large: None,
            small_list: ListState::new(0, ListAlignment::Top, px(200.0)),
            large_list: ListState::new(0, ListAlignment::Top, px(200.0)),
            selected: None,
        }
    }
}

fn hash(row: usize) -> SharedString {
    format!(
        "{:07x}",
        (row as u64 + 1).wrapping_mul(0x9E37_79B1) & 0xFFF_FFFF
    )
    .into()
}

fn row(
    data: &Loaded,
    i: usize,
    large: bool,
    selected: bool,
    view: WeakEntity<Showcase>,
) -> AnyElement {
    let p = palette();
    let graph_row = data.graph.row(i).unwrap_or_default();
    let name = if large {
        "commit-large"
    } else {
        "commit-small"
    };
    div()
        .id((name, i))
        .flex()
        .items_center()
        .gap(px(space::ITEM_X))
        .h(px(ROW_HEIGHT))
        .px(px(space::ROW_INSET_X))
        .when(selected, |d| d.bg(p.select))
        .child(
            commit_graph_row(graph_row, data.graph.width())
                .head(data.head == Some(i))
                .selected(selected),
        )
        .when_some(data.labels[i].clone(), |d, label| {
            d.child(
                div()
                    .flex_none()
                    .px(px(6.0))
                    .rounded(px(radius::MARK))
                    .bg(theme::tint(p.accent, 0.18))
                    .text_size(px(text::SMALL))
                    .text_color(p.text_strong)
                    .child(label),
            )
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(text::BODY))
                .text_color(p.text)
                .child(data.subjects[i].clone()),
        )
        .child(
            div()
                .flex_none()
                .text_size(px(text::MONOSPACE))
                .text_color(p.text_dim)
                .child(hash(i)),
        )
        .on_click(move |_, _, cx| {
            view.update(cx, |s, cx| {
                s.commit_graph.selected = Some((large, i));
                cx.notify();
            })
            .ok();
        })
        .into_any_element()
}

fn log(
    id: &'static str,
    data: Rc<Loaded>,
    state: ListState,
    large: bool,
    demo: &Demo,
    view: WeakEntity<Showcase>,
) -> AnyElement {
    let p = palette();
    let picked = demo.selected.and_then(|(l, i)| (l == large).then_some(i));
    let rows = list(state.clone(), move |i, _, _| {
        row(&data, i, large, picked == Some(i), view.clone())
    })
    .size_full();
    div()
        .relative()
        .w_full()
        .h(px(LIST_HEIGHT))
        .rounded(px(radius::ROW))
        .overflow_hidden()
        .border_1()
        .border_color(p.line)
        .bg(p.canvas)
        .child(rows)
        .child(scrollbar(id, state))
        .into_any_element()
}

pub fn page_view(view: &mut Showcase, _: &mut Window, cx: &mut Context<Showcase>) -> AnyElement {
    let weak = cx.entity().downgrade();
    let demo = &mut view.commit_graph;
    if demo.small.is_none() {
        let small = Loaded::new(sim::realistic(), ui_kit_gpui::commit_graph::MAX_LANES);
        demo.small_list = ListState::new(small.graph.len(), ListAlignment::Top, px(200.0));
        demo.small = Some(Rc::new(small));
    }
    if demo.large.is_none() {
        let large = Loaded::new(sim::generated(LARGE_COUNT), LARGE_LANE_CAP);
        demo.large_list = ListState::new(large.graph.len(), ListAlignment::Top, px(200.0));
        demo.large = Some(Rc::new(large));
    }
    let (Some(small), Some(large)) = (demo.small.clone(), demo.large.clone()) else {
        return page("Commit graph", "").into_any_element();
    };
    let small_note = small.summary();
    let large_note = format!(
        "{}; lanes past {LARGE_LANE_CAP} collapse into the last column",
        large.summary()
    );
    page(
        "Commit graph",
        "Lanes beside a commit log, laid out row by row as the log streams in; each row paints only its own segments, so it sits in a virtualized list.",
    )
    .child(block(
        "Branches and merges",
        Some(&small_note),
        log("commit-small-bar", small, demo.small_list.clone(), false, demo, weak.clone()),
    ))
    .child(block(
        "Generated history",
        Some(&large_note),
        log("commit-large-bar", large, demo.large_list.clone(), true, demo, weak),
    ))
    .into_any_element()
}
