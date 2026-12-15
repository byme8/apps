use gpui::{
    App, Div, ElementId, Rgba, Role, SharedString, Stateful, Window, canvas, div, prelude::*, px,
};

use crate::graph::{GRAPH_LABEL_GAP, GRAPH_LEGEND_GAP, Plot, Scale, nice_top, small, tip_box};
use crate::stacked_paint::{StackedScene, paint};

pub struct Band {
    pub name: SharedString,
    pub color: Rgba,
    pub values: Vec<f64>,
}

pub struct StackedGraph<'a> {
    pub label: SharedString,
    pub now: f64,
    pub window: f64,
    pub scale: Scale,
    pub times: Vec<f64>,
    pub bands: Vec<Band>,
    pub highlight: Option<usize>,
    pub describe: &'a dyn Fn(Option<usize>, usize) -> String,
    pub top_format: fn(f64) -> String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StackedProbe {
    pub band: Option<usize>,
    pub sample: usize,
}

impl StackedGraph<'_> {
    fn layers(&self) -> Vec<Vec<f64>> {
        let mut sum = vec![0.0; self.times.len()];
        self.bands
            .iter()
            .map(|b| {
                for (s, v) in sum.iter_mut().zip(&b.values) {
                    *s += v.max(0.0);
                }
                sum.clone()
            })
            .collect()
    }

    pub fn top(&self) -> f64 {
        match self.scale {
            Scale::Fixed(top) => top,
            Scale::Auto { base, floor } => {
                let since = self.now - self.window;
                let inside = |l: &Vec<f64>| -> f64 {
                    l.iter()
                        .zip(&self.times)
                        .filter(|(_, t)| **t >= since)
                        .map(|(v, _)| *v)
                        .fold(0.0, f64::max)
                };
                let max = self.layers().last().map_or(0.0, inside);
                nice_top(max, base, floor)
            }
        }
    }

    fn probe(&self, layers: &[Vec<f64>], top: f64, (x, y): (f32, f32)) -> Option<StackedProbe> {
        let t = self.now - (1.0 - f64::from(x)) * self.window;
        let since = self.now - self.window;
        let sample = (0..self.times.len())
            .filter(|&i| self.times[i] >= since)
            .min_by(|&a, &b| {
                (self.times[a] - t)
                    .abs()
                    .total_cmp(&(self.times[b] - t).abs())
            })?;
        let v = (1.0 - f64::from(y)) * top;
        let inside =
            self.times.len() >= 2 && t >= self.times[0] && t <= self.times[self.times.len() - 1];
        if !inside {
            return Some(StackedProbe { band: None, sample });
        }
        let right = self
            .times
            .partition_point(|&s| s < t)
            .min(self.times.len() - 1);
        let left = right.saturating_sub(1);
        let span = self.times[right] - self.times[left];
        let k = if span > 0.0 {
            ((t - self.times[left]) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let at = |i: usize| layers[i][left] + (layers[i][right] - layers[i][left]) * k;
        let band = (0..layers.len()).find(|&i| {
            let lower = if i == 0 { 0.0 } else { at(i - 1) };
            v >= lower && v < at(i)
        });
        Some(StackedProbe { band, sample })
    }
}

pub fn stacked_graph(
    id: impl Into<ElementId>,
    g: StackedGraph<'_>,
    window: &mut Window,
    cx: &mut App,
) -> (Stateful<Div>, Option<StackedProbe>) {
    stacked_graph_titled(id, None, g, window, cx)
}

fn top_row(title: Option<SharedString>, top: String) -> Div {
    match title {
        None => div().flex().justify_end().child(small(top)),
        Some(title) => div()
            .flex()
            .justify_between()
            .gap(px(GRAPH_LEGEND_GAP))
            .child(small(title).min_w_0().truncate())
            .child(small(top).flex_none()),
    }
}

pub fn stacked_graph_titled(
    id: impl Into<ElementId>,
    title: Option<SharedString>,
    g: StackedGraph<'_>,
    window: &mut Window,
    cx: &mut App,
) -> (Stateful<Div>, Option<StackedProbe>) {
    let id = id.into();
    let hover = window.use_keyed_state(id.clone(), cx, |_, _| None::<(f32, f32)>);
    let layers = g.layers();
    let top = g.top();
    let probe = (*hover.read(cx)).and_then(|at| g.probe(&layers, top, at));
    let tip = probe.map(|pr| {
        let t = g.times[pr.sample];
        let text = format!(
            "{} · {:.0} s ago",
            (g.describe)(pr.band, pr.sample),
            (g.now - t).max(0.0)
        );
        tip_box(text, (1.0 - (g.now - t) / g.window) as f32)
    });
    let scene = StackedScene {
        plot: Plot {
            now: g.now,
            window: g.window,
            top,
            series: Vec::new(),
        },
        layers: g.bands.iter().map(|b| b.color).zip(layers).collect(),
        highlight: probe.and_then(|p| p.band).or(g.highlight),
        rule: probe.map(|p| g.times[p.sample]),
        times: g.times,
        hover,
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
    let graph = div()
        .id(id)
        .role(Role::Image)
        .aria_label(g.label)
        .flex()
        .flex_col()
        .gap(px(GRAPH_LABEL_GAP))
        .child(top_row(title, (g.top_format)(top)))
        .child(area)
        .child(
            div()
                .flex()
                .justify_between()
                .child(small(format!("{:.0} seconds", g.window)))
                .child(small("0")),
        );
    (graph, probe)
}
