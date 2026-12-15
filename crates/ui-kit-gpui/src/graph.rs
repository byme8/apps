use gpui::{
    App, Div, ElementId, Role, SharedString, Stateful, Window, canvas, div, prelude::*, px,
    relative,
};

use crate::graph_paint::{Scene, paint};
use crate::theme::{palette, text};
use crate::widgets::tip_surface;

pub const GRAPH_COLUMNS: usize = 10;
pub const GRAPH_ROWS: usize = 4;
pub const GRAPH_LABEL_GAP: f32 = 4.0;
pub const GRAPH_LEGEND_GAP: f32 = 12.0;
pub const GRAPH_SWATCH_WIDTH: f32 = 12.0;
pub const GRAPH_SWATCH_HEIGHT: f32 = 2.0;
pub const GRAPH_TIP_OFFSET: f32 = 8.0;
const TIP_FLIP: f32 = 0.6;
const STEPS: [f64; 3] = [1.0, 2.0, 5.0];

#[derive(Clone)]
pub struct Series {
    pub name: SharedString,
    pub points: Vec<(f64, f64)>,
}

#[derive(Clone, Copy, Debug)]
pub enum Scale {
    Fixed(f64),
    Auto { base: f64, floor: f64 },
}

pub struct HistoryGraph {
    pub label: SharedString,
    pub now: f64,
    pub window: f64,
    pub scale: Scale,
    pub series: Vec<Series>,
    pub format: fn(f64) -> String,
    pub top_format: fn(f64) -> String,
}

pub(crate) struct Plot {
    pub now: f64,
    pub window: f64,
    pub top: f64,
    pub series: Vec<Series>,
}

pub fn nice_top(max: f64, base: f64, floor: f64) -> f64 {
    let top = max.max(floor);
    let mut unit = 1.0;
    while top > unit * base {
        unit *= base;
    }
    let mut scale = unit;
    loop {
        for step in STEPS {
            if top <= step * scale * (1.0 + 1e-9) {
                return step * scale;
            }
        }
        scale *= 10.0;
    }
}

impl HistoryGraph {
    pub fn top(&self) -> f64 {
        match self.scale {
            Scale::Fixed(top) => top,
            Scale::Auto { base, floor } => {
                let since = self.now - self.window;
                let max = self
                    .series
                    .iter()
                    .flat_map(|s| s.points.iter())
                    .filter(|(t, _)| *t >= since)
                    .map(|(_, v)| *v)
                    .fold(0.0, f64::max);
                nice_top(max, base, floor)
            }
        }
    }

    fn plot(self) -> Plot {
        Plot {
            top: self.top(),
            now: self.now,
            window: self.window,
            series: self.series,
        }
    }
}

pub(crate) fn small(content: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(text::SMALL))
        .text_color(palette().text_dim)
        .whitespace_nowrap()
        .child(content.into())
}

pub(crate) fn nearest(points: &[(f64, f64)], t: f64, since: f64) -> Option<usize> {
    (0..points.len())
        .filter(|&i| points[i].0 >= since)
        .min_by(|&a, &b| (points[a].0 - t).abs().total_cmp(&(points[b].0 - t).abs()))
}

fn hover_text(g: &HistoryGraph, t: f64) -> String {
    let value = |s: &Series| {
        s.points
            .iter()
            .find(|p| p.0 == t)
            .map_or("—".to_owned(), |p| (g.format)(p.1))
    };
    let values: Vec<String> = if g.series.len() == 1 {
        vec![value(&g.series[0])]
    } else {
        g.series
            .iter()
            .map(|s| format!("{} {}", s.name, value(s)))
            .collect()
    };
    format!("{} · {:.0} s ago", values.join(" · "), (g.now - t).max(0.0))
}

pub(crate) fn tip_box(content: String, at: f32) -> Div {
    let b = tip_surface()
        .absolute()
        .top(px(GRAPH_TIP_OFFSET))
        .child(content);
    if at < TIP_FLIP {
        b.left(relative(at)).ml(px(GRAPH_TIP_OFFSET))
    } else {
        b.right(relative(1.0 - at)).mr(px(GRAPH_TIP_OFFSET))
    }
}

pub fn history_graph(
    id: impl Into<ElementId>,
    g: HistoryGraph,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id = id.into();
    let hover = window.use_keyed_state(id.clone(), cx, |_, _| None::<f32>);
    let probe = (*hover.read(cx)).and_then(|f| {
        let points = &g.series.first()?.points;
        let i = nearest(
            points,
            g.now - (1.0 - f64::from(f)) * g.window,
            g.now - g.window,
        )?;
        Some(points[i].0)
    });
    let tip = probe.map(|t| tip_box(hover_text(&g, t), (1.0 - (g.now - t) / g.window) as f32));
    let label = g.label.clone();
    let top_format = g.top_format;
    let window_label = format!("{:.0} seconds", g.window);
    let legend = (g.series.len() > 1).then(|| {
        let p = palette();
        let colors = [p.accent, p.text];
        div()
            .flex()
            .gap(px(GRAPH_LEGEND_GAP))
            .children(g.series.iter().zip(colors).map(|(s, color)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(GRAPH_LABEL_GAP))
                    .child(
                        div()
                            .w(px(GRAPH_SWATCH_WIDTH))
                            .h(px(GRAPH_SWATCH_HEIGHT))
                            .bg(color),
                    )
                    .child(small(s.name.clone()))
            }))
    });
    let plot = g.plot();
    let top_label = top_format(plot.top);
    let scene = Scene {
        plot,
        grid: true,
        rule: probe,
        hover: Some(hover),
    };
    let area = div()
        .relative()
        .flex_1()
        .min_h_0()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, (), window, cx| paint(bounds, scene, window, cx),
            )
            .size_full(),
        )
        .children(tip);
    div()
        .id(id)
        .role(Role::Image)
        .aria_label(label)
        .flex()
        .flex_col()
        .gap(px(GRAPH_LABEL_GAP))
        .child(div().flex().justify_end().child(small(top_label)))
        .child(area)
        .child(
            div()
                .flex()
                .justify_between()
                .child(small(window_label))
                .child(small("0")),
        )
        .children(legend)
}

pub fn mini_graph(id: impl Into<ElementId>, g: HistoryGraph) -> Stateful<Div> {
    let label = g.label.clone();
    let scene = Scene {
        plot: g.plot(),
        grid: false,
        rule: None,
        hover: None,
    };
    div().id(id).role(Role::Image).aria_label(label).child(
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| paint(bounds, scene, window, cx),
        )
        .size_full(),
    )
}
