use gpui::{AnyElement, App, ClickEvent, Context, SharedString, Window, div, prelude::*, px};
use ui_kit_gpui::graph::{HistoryGraph, Scale, Series, history_graph, mini_graph};
use ui_kit_gpui::rail::{rail, rail_item};
use ui_kit_gpui::scrollbar::{HIT_WIDTH, TRACK_WIDTH, scrollbar};
use ui_kit_gpui::stacked::{Band, StackedGraph, stacked_graph};
use ui_kit_gpui::table::{
    Cell, Disclosure, HeaderCell, NAME_MIN_WIDTH, RowMark, SectionRow, TreeRow, header_cell,
    header_row_with_totals, note_row, section_row, section_row_marked, tree_row_marked,
};
use ui_kit_gpui::theme::{self, palette, radius, text};
use ui_kit_gpui::{glyph, icons};

use crate::Showcase;
use crate::page::{block, caption, labelled_item, page, wrap_row};

const CPU_WIDTH: f32 = 90.0;
const MEMORY_WIDTH: f32 = 110.0;
const GRAPH_WIDTH: f32 = 420.0;
const GRAPH_HEIGHT: f32 = 170.0;
const WINDOW: f64 = 60.0;
const VIEWS: [(char, &str, &str); 4] = [
    (glyph::LIST, "Processes", "Ctrl+1"),
    (glyph::CHART_LINE, "Performance", "Ctrl+2"),
    (glyph::SHIELD, "Services", "Ctrl+3"),
    (glyph::FOLDER_OPEN, "Startup apps", "Ctrl+4"),
];

#[derive(Default)]
pub struct DataDemo {
    chrome_closed: bool,
    collapsed_pinned: bool,
    view: usize,
}

fn frame() -> gpui::Div {
    let p = palette();
    div()
        .flex()
        .flex_col()
        .rounded(px(radius::CARD))
        .overflow_hidden()
        .border_1()
        .border_color(p.line)
        .bg(p.canvas)
}

fn cells(cpu: &str, memory: &str) -> Vec<Cell> {
    let p = palette();
    let (number, unit) = memory.split_once(' ').unwrap_or((memory, ""));
    vec![
        Cell {
            number: cpu.to_owned().into(),
            unit: "%".into(),
            color: p.text,
            width: CPU_WIDTH,
            unit_slot: None,
            tooltip: None,
        },
        Cell {
            number: number.to_owned().into(),
            unit: unit.to_owned().into(),
            color: p.text,
            width: MEMORY_WIDTH,
            unit_slot: None,
            tooltip: Some("Private working set".into()),
        },
    ]
}

fn process(name: &str, depth: usize, disclosure: Disclosure, cpu: &str, memory: &str) -> TreeRow {
    TreeRow {
        name: name.to_owned().into(),
        depth,
        disclosure,
        cells: cells(cpu, memory),
        selected: false,
        tooltip: SharedString::from(format!("{name}, {memory}")),
        name_min_width: NAME_MIN_WIDTH,
    }
}

pub fn table_page(view: &Showcase, cx: &mut Context<Showcase>) -> AnyElement {
    let p = palette();
    let d = &view.data;
    let header =
        |label: &str, total: &str, width: Option<f32>, arrow: Option<&'static str>| HeaderCell {
            label: label.to_owned().into(),
            arrow,
            total: Some(total.to_owned().into()),
            width,
            unit_slot: None,
            accessible: SharedString::from(format!("{label}, {total}")),
        };
    let head = header_row_with_totals()
        .child(header_cell(
            "h-name",
            header("Name", "84 processes", None, None),
        ))
        .child(header_cell(
            "h-cpu",
            header("CPU", "12 %", Some(CPU_WIDTH), Some("↓")),
        ))
        .child(header_cell(
            "h-mem",
            header("Memory", "6.20 GB", Some(MEMORY_WIDTH), None),
        ));
    let toggle_chrome = cx.listener(|this, _: &ClickEvent, _, cx| {
        this.data.chrome_closed = !this.data.chrome_closed;
        cx.notify();
    });
    let pinned = SectionRow {
        name: "Pinned".into(),
        count: "3 processes".into(),
        count_color: None,
        disclosure: if d.collapsed_pinned {
            Disclosure::Collapsed
        } else {
            Disclosure::Expanded
        },
        selected: false,
        name_min_width: NAME_MIN_WIDTH,
    };
    let entity = cx.entity().downgrade();
    let mut body =
        div()
            .flex()
            .flex_col()
            .child(head)
            .child(section_row("s-pinned", pinned, move |_, cx| {
                let _ = entity.update(cx, |this, cx| {
                    this.data.collapsed_pinned = !this.data.collapsed_pinned;
                    cx.notify();
                });
            }));
    if !d.collapsed_pinned {
        let open = !d.chrome_closed;
        let entity = cx.entity().downgrade();
        let chrome = process(
            "chrome.exe",
            0,
            if open {
                Disclosure::Expanded
            } else {
                Disclosure::Collapsed
            },
            "6.4",
            "1.42 GB",
        );
        body = body.child(
            tree_row_marked(
                "r-chrome",
                chrome,
                RowMark::Focused,
                p.text,
                move |_, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        this.data.chrome_closed = !this.data.chrome_closed;
                        cx.notify();
                    });
                },
            )
            .on_click(toggle_chrome),
        );
        if open {
            body = body
                .child(tree_row_marked(
                    "r-gpu",
                    process("GPU process", 1, Disclosure::Leaf, "2.1", "310 MB"),
                    RowMark::Plain,
                    p.text,
                    |_, _| {},
                ))
                .child(tree_row_marked(
                    "r-render",
                    process(
                        "Renderer, a tab with a very long title that is cut",
                        1,
                        Disclosure::Leaf,
                        "0.8",
                        "212 MB",
                    ),
                    RowMark::Selected,
                    p.text,
                    |_, _| {},
                ));
        }
        body = body
            .child(tree_row_marked(
                "r-code",
                process("Code.exe", 0, Disclosure::Collapsed, "1.2", "880 MB"),
                RowMark::Cursor,
                p.text,
                |_, _| {},
            ))
            .child(tree_row_marked(
                "r-explorer",
                process(
                    "explorer.exe (ancestor of a match)",
                    0,
                    Disclosure::Leaf,
                    "0.3",
                    "96.0 MB",
                ),
                RowMark::Plain,
                p.text_dim,
                |_, _| {},
            ));
    }
    let invalid = SectionRow {
        name: "Games".into(),
        count: "Invalid pattern".into(),
        count_color: Some(p.danger),
        disclosure: Disclosure::Expanded,
        selected: false,
        name_min_width: NAME_MIN_WIDTH,
    };
    let all = SectionRow {
        name: "Background".into(),
        count: "0 processes".into(),
        count_color: None,
        disclosure: Disclosure::Expanded,
        selected: true,
        name_min_width: NAME_MIN_WIDTH,
    };
    body = body
        .child(section_row_marked(
            "s-games",
            invalid,
            RowMark::Cursor,
            |_, _| {},
        ))
        .child(note_row("No matching processes.", 1))
        .child(section_row("s-all", all, |_, _| {}));
    page("Tree table", "A disclosable name column and right-aligned numeric columns; rows by RowMark.")
        .child(block(
            "Header, section, tree and note rows",
            Some("table::header_row, header_cell, section_row(_marked), tree_row_marked, note_row; click chrome.exe or a chevron"),
            frame().w(px(760.0)).child(body),
        ))
        .child(caption(
            "Rows top to bottom: section, Focused, Plain, Selected, Cursor, tinted Plain; section Cursor with a danger count, note, section selected.",
        ))
        .into_any_element()
}

pub fn rail_page(view: &Showcase, cx: &mut Context<Showcase>) -> AnyElement {
    let p = palette();
    let current = view.data.view;
    let mut nav = rail("rail", "Views");
    for (i, (g, label, key)) in VIEWS.into_iter().enumerate() {
        nav = nav.child(
            rail_item(("rail", i), g, label, key, i == current).on_click(cx.listener(
                move |this, _: &ClickEvent, _, cx| {
                    this.data.view = i;
                    cx.notify();
                },
            )),
        );
    }
    let shown = div()
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .text_color(p.text_dim)
        .child(VIEWS[current].1);
    page(
        "Rail",
        "The view switcher down the left edge; it never uses accent.",
    )
    .child(block(
        "Navigation rail",
        Some("rail::rail, rail_item; hover for the tooltip, click or Tab then Up / Down and Space"),
        frame()
            .flex_row()
            .w(px(480.0))
            .h(px(300.0))
            .child(nav)
            .child(shown),
    ))
    .into_any_element()
}

fn wave(t: f64, phase: f64, scale: f64) -> f64 {
    (((t * 0.21 + phase).sin() * 0.5 + 0.5) * 0.7 + ((t * 0.9 + phase).sin() * 0.5 + 0.5) * 0.3)
        * scale
}

fn series(name: &str, phase: f64, scale: f64) -> Series {
    Series {
        name: name.to_owned().into(),
        points: (0..=60)
            .map(|i| (f64::from(i), wave(f64::from(i), phase, scale)))
            .collect(),
    }
}

fn percent(v: f64) -> String {
    format!("{v:.1} %")
}

fn percent_top(v: f64) -> String {
    format!("{v:.0} %")
}

fn megabytes(v: f64) -> String {
    format!("{v:.0} MB/s")
}

fn history(
    label: &str,
    series: Vec<Series>,
    scale: Scale,
    format: fn(f64) -> String,
    top: fn(f64) -> String,
) -> HistoryGraph {
    HistoryGraph {
        label: label.to_owned().into(),
        now: WINDOW,
        window: WINDOW,
        scale,
        series,
        format,
        top_format: top,
    }
}

pub fn graphs_page(_: &Showcase, window: &mut Window, cx: &mut App) -> AnyElement {
    let cpu = history(
        "CPU, 40 percent",
        vec![series("CPU", 0.0, 80.0)],
        Scale::Fixed(100.0),
        percent,
        percent_top,
    );
    let disk = history(
        "Disk",
        vec![series("Read", 1.0, 140.0), series("Write", 2.5, 60.0)],
        Scale::Auto {
            base: 1000.0,
            floor: 1.0,
        },
        megabytes,
        megabytes,
    );
    let mini = history(
        "CPU 3",
        vec![series("CPU", 3.0, 60.0)],
        Scale::Fixed(100.0),
        percent,
        percent_top,
    );
    let times: Vec<f64> = (0..=30).map(|i| f64::from(i) * 2.0).collect();
    let names = ["chrome.exe", "Code.exe", "Other"];
    let bands = names
        .iter()
        .enumerate()
        .map(|(i, name)| Band {
            name: (*name).into(),
            color: if i == 2 {
                theme::series().other
            } else {
                theme::series().color(i)
            },
            values: times
                .iter()
                .map(|&t| 200.0 + wave(t, i as f64, 400.0))
                .collect(),
        })
        .collect();
    let describe =
        |band: Option<usize>, _: usize| band.map_or("Total".to_owned(), |b| names[b].to_owned());
    let (stacked, _) = stacked_graph(
        "stacked",
        StackedGraph {
            label: "Dedicated GPU memory".into(),
            now: WINDOW,
            window: WINDOW,
            scale: Scale::Auto {
                base: 1024.0,
                floor: 1.0,
            },
            times,
            bands,
            highlight: Some(1),
            describe: &describe,
            top_format: |v| format!("{v:.0} MB"),
        },
        window,
        cx,
    );
    let sized = |el: AnyElement| {
        div()
            .w(px(GRAPH_WIDTH))
            .h(px(GRAPH_HEIGHT))
            .flex()
            .flex_col()
            .child(div().flex_1().flex().flex_col().child(el))
    };
    page("Graphs", "Values over time on a canvas; hover a graph for the rule and the tooltip.")
        .child(block(
            "History graph",
            Some("graph::history_graph: one series fixed at 100 %, two series on an auto scale with a legend"),
            wrap_row(vec![
                sized(history_graph("cpu", cpu, window, cx).flex_1().into_any_element()).into_any_element(),
                sized(history_graph("disk", disk, window, cx).flex_1().into_any_element()).into_any_element(),
            ]),
        ))
        .child(block(
            "Stacked graph and mini graph",
            Some("stacked::stacked_graph with band 1 highlighted; graph::mini_graph at 120 x 60"),
            wrap_row(vec![
                sized(stacked.flex_1().into_any_element()).into_any_element(),
                labelled_item("mini_graph", div().w(px(120.0)).h(px(60.0)).child(mini_graph("mini", mini).size_full()))
                    .into_any_element(),
            ]),
        ))
        .into_any_element()
}

pub fn scrollbar_page(view: &Showcase) -> AnyElement {
    let p = palette();
    let mut rows = div()
        .id("scroll-rows")
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&view.scroll)
        .flex()
        .flex_col();
    for i in 1..=40 {
        rows = rows.child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap(px(8.0))
                .h(px(26.0))
                .px(px(10.0))
                .child(icons::file())
                .child(
                    div()
                        .text_size(px(text::BODY))
                        .child(format!("recording-{i:02}.wav")),
                ),
        );
    }
    let area = frame()
        .relative()
        .w(px(360.0))
        .h(px(260.0))
        .child(rows)
        .child(scrollbar("scroll-bar", view.scroll.clone()));
    page("Scrollbar", "An overlay bar that takes no layout room and shows only while scrolling or hovered.")
        .child(block(
            "Overlay scrollbar",
            Some("scrollbar::scrollbar over a ScrollHandle; press Down to scroll, hover the right edge to expand it"),
            div()
                .flex()
                .gap(px(24.0))
                .child(area)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .text_color(p.text_dim)
                        .child(caption(format!("drawn strip {TRACK_WIDTH} wide; hit strip {HIT_WIDTH} wide")))
                        .child(caption("the bar fades after its hold time; hovering the strip keeps it")),
                ),
        ))
        .into_any_element()
}
