use gpui::{
    App, BorderStyle, Bounds, Hsla, IntoElement, PathBuilder, Pixels, Rgba, Window, canvas, fill,
    point, prelude::*, px, quad, size, transparent_black,
};

use crate::columns::ROW_HEIGHT;
use crate::commit_graph::{GraphRow, OTHER_COLOR, Span};
use crate::theme::{palette, series, space, stroke};

pub const LANE_WIDTH: f32 = space::ITEM_X * 2.0;
pub const NODE_RADIUS: f32 = 4.0;
pub const MERGE_RADIUS: f32 = 2.5;
pub const RING_RADIUS: f32 = 7.0;

pub fn lane_color(color: u8) -> Rgba {
    if color == OTHER_COLOR {
        series().other
    } else {
        series().color(usize::from(color))
    }
}

#[derive(IntoElement)]
pub struct CommitGraphRow {
    row: GraphRow,
    lanes: usize,
    height: f32,
    head: bool,
    selected: bool,
}

pub fn commit_graph_row(row: GraphRow, lanes: usize) -> CommitGraphRow {
    CommitGraphRow {
        row,
        lanes,
        height: ROW_HEIGHT,
        head: false,
        selected: false,
    }
}

impl CommitGraphRow {
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn head(mut self, head: bool) -> Self {
        self.head = head;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

impl RenderOnce for CommitGraphRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let width = self.lanes.max(1) as f32 * LANE_WIDTH;
        let height = self.height;
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| paint(bounds, &self, window),
        )
        .flex_none()
        .w(px(width))
        .h(px(height))
    }
}

fn lane_x(bounds: Bounds<Pixels>, lane: u8) -> Pixels {
    bounds.origin.x + px((f32::from(lane) + 0.5) * LANE_WIDTH)
}

fn disc(
    center: gpui::Point<Pixels>,
    radius: f32,
    fill_color: Hsla,
    ring: Option<(f32, Hsla)>,
    window: &mut Window,
) {
    let r = px(radius);
    let bounds = Bounds::new(point(center.x - r, center.y - r), size(r * 2.0, r * 2.0));
    let (width, edge) = ring.map_or((px(0.0), transparent_black()), |(w, c)| (px(w), c));
    window.paint_quad(quad(
        bounds,
        r,
        fill_color,
        width,
        edge,
        BorderStyle::default(),
    ));
}

fn paint(bounds: Bounds<Pixels>, r: &CommitGraphRow, window: &mut Window) {
    let top = bounds.origin.y;
    let mid = top + bounds.size.height / 2.0;
    let bottom = top + bounds.size.height;
    let w = px(stroke::BOLD);
    for s in &r.row.segments {
        let color = lane_color(s.color);
        let (y0, y1) = match s.span {
            Span::Full => (top, bottom),
            Span::Top => (top, mid),
            Span::Bottom => (mid, bottom),
        };
        let (x0, x1) = (lane_x(bounds, s.from), lane_x(bounds, s.to));
        if s.from == s.to {
            window.paint_quad(fill(
                Bounds::new(point(x0 - w / 2.0, y0), size(w, y1 - y0)),
                color,
            ));
            continue;
        }
        let ym = (y0 + y1) / 2.0;
        let mut path = PathBuilder::stroke(w);
        path.move_to(point(x0, y0));
        path.cubic_bezier_to(point(x1, y1), point(x0, ym), point(x1, ym));
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    }
    let center = point(lane_x(bounds, r.row.lane), mid);
    let color = Hsla::from(lane_color(r.row.color));
    if r.head || r.selected {
        let ring = if r.selected {
            Hsla::from(palette().text_strong)
        } else {
            color
        };
        disc(
            center,
            RING_RADIUS,
            transparent_black(),
            Some((stroke::MARK, ring)),
            window,
        );
    }
    let radius = if r.row.merge {
        MERGE_RADIUS
    } else {
        NODE_RADIUS
    };
    disc(center, radius, color, None, window);
}
