use gpui::{App, Window};

use super::draw::{Align, chip, color, depth_color, fill, stroke};
use super::nodes::{Findings, Node};
use super::rect::Rect;
use super::report::number;
use super::{CHIP_TEXT, CLIP_COLOR, MARK_COLOR, OVERLAP_COLOR, TOLERANCE};

pub(super) struct HoverMap {
    pub(super) window: Rect,
    pub(super) boxes: Vec<(Rect, usize, usize)>,
}

impl HoverMap {
    pub(super) fn at(&self, x: f32, y: f32) -> Option<usize> {
        if !self.window.contains(x, y) {
            return None;
        }
        let under = || {
            self.boxes
                .iter()
                .enumerate()
                .filter(move |&(_, &(rect, _, _))| rect.positive() && rect.contains(x, y))
        };
        let layer = under().map(|(_, &(_, layer, _))| layer).max()?;
        under()
            .filter(|&(_, &(_, at, _))| at == layer)
            .max_by(|&(_, a), &(_, b)| a.2.cmp(&b.2).then(b.0.area().total_cmp(&a.0.area())))
            .map(|(index, _)| index)
    }
}

pub(super) fn paint_structure(
    window: &mut Window,
    cx: &mut App,
    nodes: &[Node],
    hover: Option<usize>,
) {
    for node in nodes {
        if !node.visible.positive() {
            continue;
        }
        let tone = if node.mark {
            color(MARK_COLOR, 0.75)
        } else if node.children.is_empty() {
            color(depth_color(node.depth), 0.45)
        } else {
            color(depth_color(node.depth), 1.0)
        };
        stroke(window, node.visible, 1.0, tone, 0.0);
    }
    if let Some(index) = hover {
        paint_measure(window, cx, nodes, index);
    }
}

fn paint_measure(window: &mut Window, cx: &mut App, nodes: &[Node], index: usize) {
    let bounds = Rect::window(window);
    let node = &nodes[index];
    let me = node.visible;
    let tone = depth_color(node.depth);
    fill(window, me, color(tone, 0.18));
    stroke(window, me, 2.0, color(tone, 1.0), 0.0);

    if let Some(parent) = node.parent {
        let around = nodes[parent].visible;
        let siblings: Vec<Rect> = nodes[parent]
            .children
            .iter()
            .filter(|&&child| child != index)
            .map(|&child| nodes[child].visible)
            .filter(|rect| rect.positive())
            .collect();
        let beside = |rect: &&Rect| rect.t < me.b && rect.b > me.t;
        let stacked = |rect: &&Rect| rect.l < me.r && rect.r > me.l;
        let left = siblings
            .iter()
            .filter(beside)
            .map(|rect| rect.r)
            .filter(|&edge| edge <= me.l + TOLERANCE)
            .fold(around.l, f32::max);
        let right = siblings
            .iter()
            .filter(beside)
            .map(|rect| rect.l)
            .filter(|&edge| edge >= me.r - TOLERANCE)
            .fold(around.r, f32::min);
        let top = siblings
            .iter()
            .filter(stacked)
            .map(|rect| rect.b)
            .filter(|&edge| edge <= me.t + TOLERANCE)
            .fold(around.t, f32::max);
        let bottom = siblings
            .iter()
            .filter(stacked)
            .map(|rect| rect.t)
            .filter(|&edge| edge >= me.b - TOLERANCE)
            .fold(around.b, f32::min);

        let (mx, my) = me.center();
        let gaps = [
            ((left, my), (me.l, my)),
            ((me.r, my), (right, my)),
            ((mx, top), (mx, me.t)),
            ((mx, me.b), (mx, bottom)),
        ];
        for (from, to) in gaps {
            let gap = (to.0 - from.0) + (to.1 - from.1);
            if gap > TOLERANCE {
                let line = Rect {
                    l: from.0,
                    t: from.1,
                    r: to.0.max(from.0 + 1.0),
                    b: to.1.max(from.1 + 1.0),
                };
                fill(window, line, color(CHIP_TEXT, 1.0));
                chip(
                    window,
                    cx,
                    ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0),
                    (Align::Center, Align::Center),
                    number(gap),
                    bounds,
                );
            }
        }
    }

    chip(
        window,
        cx,
        (me.l, me.t - 2.0),
        (Align::Start, Align::End),
        format!(
            "#{index} {}  {} × {}",
            node.name(),
            number(node.rect.width()),
            number(node.rect.height()),
        ),
        bounds,
    );
}

pub(super) fn paint_issues(window: &mut Window, cx: &mut App, nodes: &[Node], findings: &Findings) {
    let bounds = Rect::window(window);
    let clip = color(CLIP_COLOR, 1.0);
    for (index, hidden) in &findings.clipped {
        if hidden.gone {
            continue;
        }
        let shown = nodes[*index].visible;
        stroke(window, shown, 1.5, clip, 0.0);
        let (mx, my) = shown.center();
        for (side, amount) in hidden.sides() {
            let (at, anchor) = match side {
                "left" => ((shown.l + 4.0, my), (Align::Start, Align::Center)),
                "right" => ((shown.r - 4.0, my), (Align::End, Align::Center)),
                "above" => ((mx, shown.t + 4.0), (Align::Center, Align::Start)),
                _ => ((mx, shown.b - 4.0), (Align::Center, Align::End)),
            };
            let rect = chip(
                window,
                cx,
                at,
                anchor,
                format!("{} hidden {side}", number(amount)),
                bounds,
            );
            stroke(window, rect, 1.0, clip, 3.0);
        }
    }
    let overlap_tone = color(OVERLAP_COLOR, 1.0);
    for overlap in &findings.overlaps {
        for index in [overlap.first, overlap.second] {
            stroke(window, nodes[index].visible, 1.5, overlap_tone, 0.0);
        }
        fill(window, overlap.area, color(OVERLAP_COLOR, 0.45));
        let rect = chip(
            window,
            cx,
            (overlap.area.l, overlap.area.t),
            (Align::Start, Align::End),
            format!(
                "overlap {} × {}",
                number(overlap.area.width()),
                number(overlap.area.height()),
            ),
            bounds,
        );
        stroke(window, rect, 1.0, overlap_tone, 3.0);
    }
}
