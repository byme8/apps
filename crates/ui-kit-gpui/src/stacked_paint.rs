use gpui::{
    App, BorderStyle, Bounds, ContentMask, DispatchPhase, Entity, Hsla, MouseMoveEvent, PathBuilder, Pixels,
    Point, Rgba, Window, point, px, quad, size, transparent_black,
};

use crate::graph::Plot;
use crate::graph_paint::{at, grid};
use crate::inspect;
use crate::theme::{palette, radius, tint};

pub const STACKED_FILL_ALPHA: f32 = 0.55;
pub const STACKED_HIGHLIGHT_ALPHA: f32 = 0.85;
pub const STACKED_DIM_ALPHA: f32 = 0.16;
pub const STACKED_DIM_EDGE_ALPHA: f32 = 0.35;
pub const STACKED_OUTLINE: f32 = 2.0;

pub(crate) struct StackedScene {
    pub plot: Plot,
    pub times: Vec<f64>,
    pub layers: Vec<(Rgba, Vec<f64>)>,
    pub highlight: Option<usize>,
    pub rule: Option<f64>,
    pub hover: Entity<Option<(f32, f32)>>,
}

fn edge(bounds: Bounds<Pixels>, plot: &Plot, times: &[f64], values: &[f64]) -> Vec<Point<Pixels>> {
    times.iter().zip(values).map(|(&t, &v)| at(bounds, plot, t, v)).collect()
}

fn stroke(points: &[Point<Pixels>], width: f32, color: Rgba, window: &mut Window) {
    let Some((&first, rest)) = points.split_first() else {
        return;
    };
    let mut path = PathBuilder::stroke(px(width));
    path.move_to(first);
    for &p in rest {
        path.line_to(p);
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn band(top: &[Point<Pixels>], base: &[Point<Pixels>], color: Rgba, window: &mut Window) {
    let Some(&first) = top.first() else {
        return;
    };
    let mut path = PathBuilder::fill();
    path.move_to(first);
    for &p in top.iter().skip(1).chain(base.iter().rev()) {
        path.line_to(p);
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

pub(crate) fn paint(bounds: Bounds<Pixels>, scene: StackedScene, window: &mut Window, cx: &mut App) {
    let p = palette();
    let inner = Bounds::new(
        point(bounds.origin.x + px(1.0), bounds.origin.y + px(1.0)),
        size(bounds.size.width - px(2.0), bounds.size.height - px(2.0)),
    );
    let StackedScene { plot, times, layers, highlight, rule, hover } = scene;
    window.with_content_mask(Some(ContentMask { bounds: inner }), |window| {
        grid(bounds, p.line, window);
        if times.len() >= 2 {
            let zero = vec![0.0; times.len()];
            let mut outline = None;
            for (i, (color, upper)) in layers.iter().enumerate() {
                let lower = if i == 0 { &zero } else { &layers[i - 1].1 };
                let top = edge(inner, &plot, &times, upper);
                let base = edge(inner, &plot, &times, lower);
                let (fill, line) = match highlight {
                    None => (STACKED_FILL_ALPHA, 1.0),
                    Some(h) if h == i => (STACKED_HIGHLIGHT_ALPHA, 1.0),
                    Some(_) => (STACKED_DIM_ALPHA, STACKED_DIM_EDGE_ALPHA),
                };
                band(&top, &base, tint(*color, fill), window);
                stroke(&top, 1.0, tint(*color, line), window);
                if highlight == Some(i) {
                    outline = Some((top, base));
                }
            }
            if let Some((top, base)) = outline {
                stroke(&top, STACKED_OUTLINE, p.text_strong, window);
                stroke(&base, STACKED_OUTLINE, p.text_strong, window);
            }
        }
        if let Some(t) = rule {
            let x = at(inner, &plot, t, 0.0).x;
            let line = Bounds::new(point(x, inner.origin.y), size(px(1.0), inner.size.height));
            window.paint_quad(gpui::fill(line, p.line_strong));
        }
    });
    window.paint_quad(quad(
        bounds,
        px(radius::ROW),
        transparent_black(),
        px(1.0),
        Hsla::from(p.line),
        BorderStyle::default(),
    ));
    inspect::mark(window, cx, "stacked graph", bounds);
    window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
        if phase != DispatchPhase::Bubble {
            return;
        }
        let next = bounds.contains(&e.position).then(|| {
            let x = f32::from(e.position.x - inner.origin.x) / f32::from(inner.size.width);
            let y = f32::from(e.position.y - inner.origin.y) / f32::from(inner.size.height);
            (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0))
        });
        if *hover.read(cx) != next {
            hover.update(cx, |h, cx| {
                *h = next;
                cx.notify();
            });
        }
    });
}
