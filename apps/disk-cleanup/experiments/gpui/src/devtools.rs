use std::fmt::Write as _;
use std::path::PathBuf;

use gpui::{
    AnyElement, App, BorderStyle, Bounds, Context, DispatchPhase, Global, Hsla, MouseExitEvent,
    MouseMoveEvent, Pixels, SharedString, TextAlign, TextRun, Window, canvas, div, font, point,
    prelude::*, px, quad, rgba, size,
};

use crate::app::DiskView;
use crate::kit::inspect::{self, InspectEntry, REPORT_VARIABLE};
use crate::state::DevView;
use crate::theme;

const DEPTH_COLORS: [u32; 6] = [0x4FC3F7, 0xBA68C8, 0x81C784, 0xFFB74D, 0xF06292, 0xFFF176];
const OVERLAP_COLOR: u32 = 0xFF2BD6;
const CLIP_COLOR: u32 = 0x35D0FF;
const MARK_COLOR: u32 = 0xFFFFFF;
const CHIP_FILL: u32 = 0x090B0F;
const CHIP_FILL_ALPHA: f32 = 235.0 / 255.0;
const CHIP_TEXT: u32 = 0xF3F5F8;

const MIN_OVERLAP: f32 = 1.0;
const TOLERANCE: f32 = 0.5;
const CHIP_FONT: f32 = 11.0;
const CHIP_LINE: f32 = 14.0;
const CHIP_PAD_X: f32 = 5.0;
const CHIP_PAD_Y: f32 = 2.0;

#[derive(Default)]
pub struct DevtoolsUi {}

struct Report {
    path: Option<PathBuf>,
    last: String,
}

impl Default for Report {
    fn default() -> Self {
        Self {
            path: std::env::var_os(REPORT_VARIABLE).map(PathBuf::from),
            last: String::new(),
        }
    }
}

impl Global for Report {}

#[derive(Clone, Copy, PartialEq, Default)]
struct Rect {
    l: f32,
    t: f32,
    r: f32,
    b: f32,
}

impl Rect {
    fn from_bounds(bounds: Bounds<Pixels>) -> Self {
        let l = f32::from(bounds.origin.x);
        let t = f32::from(bounds.origin.y);
        Self {
            l,
            t,
            r: l + f32::from(bounds.size.width),
            b: t + f32::from(bounds.size.height),
        }
    }

    fn window(window: &Window) -> Self {
        let viewport = window.viewport_size();
        Self {
            l: 0.0,
            t: 0.0,
            r: f32::from(viewport.width),
            b: f32::from(viewport.height),
        }
    }

    fn bounds(self) -> Bounds<Pixels> {
        Bounds::new(
            point(px(self.l), px(self.t)),
            size(px(self.width()), px(self.height())),
        )
    }

    fn width(self) -> f32 {
        self.r - self.l
    }

    fn height(self) -> f32 {
        self.b - self.t
    }

    fn area(self) -> f32 {
        self.width().max(0.0) * self.height().max(0.0)
    }

    fn positive(self) -> bool {
        self.width() > 0.0 && self.height() > 0.0
    }

    fn finite(self) -> bool {
        [self.l, self.t, self.r, self.b].iter().all(|v| v.is_finite())
    }

    fn intersect(self, other: Self) -> Self {
        Self {
            l: self.l.max(other.l),
            t: self.t.max(other.t),
            r: self.r.min(other.r),
            b: self.b.min(other.b),
        }
    }

    fn expand(self, by: f32) -> Self {
        Self {
            l: self.l - by,
            t: self.t - by,
            r: self.r + by,
            b: self.b + by,
        }
    }

    fn contains_rect(self, other: Self) -> bool {
        self.l <= other.l && self.t <= other.t && self.r >= other.r && self.b >= other.b
    }

    fn contains(self, x: f32, y: f32) -> bool {
        x >= self.l && x <= self.r && y >= self.t && y <= self.b
    }

    fn center(self) -> (f32, f32) {
        ((self.l + self.r) / 2.0, (self.t + self.b) / 2.0)
    }

    fn translate(self, dx: f32, dy: f32) -> Self {
        Self {
            l: self.l + dx,
            t: self.t + dy,
            r: self.r + dx,
            b: self.b + dy,
        }
    }
}

struct Node {
    label: SharedString,
    mark: bool,
    layer: usize,
    rect: Rect,
    visible: Rect,
    parent: Option<usize>,
    children: Vec<usize>,
    depth: usize,
}

impl Node {
    fn name(&self) -> String {
        format!("mark \"{}\"", self.label)
    }

    fn hidden(&self) -> Hidden {
        if !self.visible.positive() {
            return Hidden {
                gone: true,
                ..Hidden::default()
            };
        }
        Hidden {
            gone: false,
            left: self.visible.l - self.rect.l,
            above: self.visible.t - self.rect.t,
            right: self.rect.r - self.visible.r,
            below: self.rect.b - self.visible.b,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Hidden {
    gone: bool,
    left: f32,
    above: f32,
    right: f32,
    below: f32,
}

impl Hidden {
    fn any(&self) -> bool {
        self.gone
            || [self.left, self.above, self.right, self.below]
                .iter()
                .any(|&side| side > TOLERANCE)
    }

    fn sides(&self) -> impl Iterator<Item = (&'static str, f32)> {
        [
            ("left", self.left),
            ("above", self.above),
            ("right", self.right),
            ("below", self.below),
        ]
        .into_iter()
        .filter(|&(_, amount)| amount > TOLERANCE)
    }
}

struct Overlap {
    first: usize,
    second: usize,
    area: Rect,
}

struct Findings {
    overlaps: Vec<Overlap>,
    clipped: Vec<(usize, Hidden)>,
}

fn collect(entries: &[InspectEntry]) -> Vec<Node> {
    let mut slots: Vec<Option<usize>> = vec![None; entries.len()];
    let mut nodes: Vec<Node> = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let rect = Rect::from_bounds(entry.bounds);
        if !rect.finite() || !rect.positive() {
            continue;
        }
        let mut ancestor = entry.parent;
        let parent = loop {
            match ancestor {
                Some(at) if at < index => match slots[at] {
                    Some(kept) => break Some(kept),
                    None => ancestor = entries[at].parent,
                },
                _ => break None,
            }
        };
        slots[index] = Some(nodes.len());
        nodes.push(Node {
            label: entry.name.clone(),
            mark: entry.mark,
            layer: entry.layer_root.map_or(0, |root| root + 1),
            rect,
            visible: rect.intersect(Rect::from_bounds(entry.clip)),
            parent,
            children: Vec::new(),
            depth: parent.map_or(0, |parent| nodes[parent].depth + 1),
        });
        if let Some(parent) = parent {
            let child = nodes.len() - 1;
            nodes[parent].children.push(child);
        }
    }
    nodes
}

fn find(nodes: &[Node]) -> Findings {
    let mut overlaps = Vec::new();
    for node in nodes {
        let mut shown: Vec<usize> = node
            .children
            .iter()
            .copied()
            .filter(|&child| nodes[child].visible.positive())
            .collect();
        shown.sort_by(|&a, &b| nodes[a].visible.t.total_cmp(&nodes[b].visible.t));
        for (at, &first) in shown.iter().enumerate() {
            let a = nodes[first].visible;
            for &second in &shown[at + 1..] {
                let b = nodes[second].visible;
                if b.t >= a.b {
                    break;
                }
                let area = a.intersect(b);
                let nested =
                    a.expand(TOLERANCE).contains_rect(b) || b.expand(TOLERANCE).contains_rect(a);
                if nodes[first].layer == nodes[second].layer
                    && area.width() > MIN_OVERLAP
                    && area.height() > MIN_OVERLAP
                    && !nested
                {
                    overlaps.push(Overlap {
                        first,
                        second,
                        area,
                    });
                }
            }
        }
    }

    let mut clipped = Vec::new();
    let mut pending: Vec<usize> = (0..nodes.len())
        .rev()
        .filter(|&index| nodes[index].parent.is_none())
        .collect();
    while let Some(index) = pending.pop() {
        let hidden = nodes[index].hidden();
        if hidden.any() {
            clipped.push((index, hidden));
        } else {
            pending.extend(nodes[index].children.iter().rev());
        }
    }
    Findings { overlaps, clipped }
}

fn number(value: f32) -> String {
    let rounded = (value * 10.0).round() / 10.0;
    if rounded.fract() == 0.0 {
        format!("{rounded:.0}")
    } else {
        format!("{rounded:.1}")
    }
}

fn size_text(rect: Rect) -> String {
    format!("{}x{}", number(rect.width()), number(rect.height()))
}

fn place(rect: Rect) -> String {
    format!("{},{} {}", number(rect.l), number(rect.t), size_text(rect))
}

fn report(window: Rect, nodes: &[Node], findings: &Findings) -> String {
    let mut text = String::new();
    let _ = writeln!(text, "window {}", size_text(window));
    let _ = writeln!(text, "overlaps {}", findings.overlaps.len());
    for overlap in &findings.overlaps {
        let _ = writeln!(
            text,
            "  #{} {} and #{} {} share {}",
            overlap.first,
            nodes[overlap.first].name(),
            overlap.second,
            nodes[overlap.second].name(),
            place(overlap.area),
        );
    }
    let _ = writeln!(text, "clipped {}", findings.clipped.len());
    for (index, hidden) in &findings.clipped {
        let node = &nodes[*index];
        let detail = if hidden.gone {
            "nothing visible".to_owned()
        } else {
            let sides: Vec<String> = hidden
                .sides()
                .map(|(side, amount)| format!("{} {side}", number(amount)))
                .collect();
            format!(
                "{} visible, hidden {}",
                size_text(node.visible),
                sides.join(", ")
            )
        };
        let _ = writeln!(
            text,
            "  #{index} {} {}: {detail}",
            node.name(),
            size_text(node.rect),
        );
    }
    let _ = writeln!(text, "tree");
    for (index, node) in nodes.iter().enumerate() {
        let _ = writeln!(
            text,
            "{}#{index} {} {}",
            "  ".repeat(node.depth),
            node.name(),
            place(node.rect),
        );
    }
    text
}

fn color(rgb: u32, alpha: f32) -> Hsla {
    let mut color: Hsla = rgba((rgb << 8) | 0xFF).into();
    color.a = alpha;
    color
}

fn depth_color(depth: usize) -> u32 {
    DEPTH_COLORS[depth % DEPTH_COLORS.len()]
}

fn stroke(window: &mut Window, rect: Rect, width: f32, color: Hsla, radius: f32) {
    window.paint_quad(quad(
        rect.bounds(),
        px(radius),
        gpui::transparent_black(),
        px(width),
        color,
        BorderStyle::Solid,
    ));
}

fn fill(window: &mut Window, rect: Rect, color: Hsla) {
    window.paint_quad(gpui::fill(rect.bounds(), color));
}

#[derive(Clone, Copy)]
enum Align {
    Start,
    Center,
    End,
}

impl Align {
    fn offset(self, extent: f32) -> f32 {
        match self {
            Self::Start => 0.0,
            Self::Center => extent / 2.0,
            Self::End => extent,
        }
    }
}

fn chip(
    window: &mut Window,
    cx: &mut App,
    at: (f32, f32),
    anchor: (Align, Align),
    text: String,
    bounds: Rect,
) -> Rect {
    let run = TextRun {
        len: text.len(),
        font: font(theme::fonts(cx).body.clone()),
        color: color(CHIP_TEXT, 1.0),
        ..Default::default()
    };
    let line = window
        .text_system()
        .shape_line(text.into(), px(CHIP_FONT), &[run], None);
    let width = f32::from(line.width) + CHIP_PAD_X * 2.0;
    let height = CHIP_LINE + CHIP_PAD_Y * 2.0;
    let l = at.0 - anchor.0.offset(width);
    let t = at.1 - anchor.1.offset(height);
    let mut rect = Rect {
        l,
        t,
        r: l + width,
        b: t + height,
    };
    rect = rect.translate(
        (bounds.l - rect.l).max(0.0) - (rect.r - bounds.r).max(0.0),
        (bounds.t - rect.t).max(0.0) - (rect.b - bounds.b).max(0.0),
    );
    window.paint_quad(quad(
        rect.bounds(),
        px(3.0),
        color(CHIP_FILL, CHIP_FILL_ALPHA),
        px(0.0),
        gpui::transparent_black(),
        BorderStyle::Solid,
    ));
    let _ = line.paint(
        point(px(rect.l + CHIP_PAD_X), px(rect.t + CHIP_PAD_Y)),
        px(CHIP_LINE),
        TextAlign::Left,
        None,
        window,
        cx,
    );
    rect
}

struct HoverMap {
    window: Rect,
    boxes: Vec<(Rect, usize, usize)>,
}

impl HoverMap {
    fn at(&self, x: f32, y: f32) -> Option<usize> {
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

fn paint_structure(window: &mut Window, cx: &mut App, nodes: &[Node], hover: Option<usize>) {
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

fn paint_issues(window: &mut Window, cx: &mut App, nodes: &[Node], findings: &Findings) {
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

fn paint(mode: DevView, window: &mut Window, cx: &mut App) {
    let bounds = Rect::window(window);
    let nodes = collect(inspect::entries(cx));
    let findings = find(&nodes);

    let state = cx.default_global::<Report>();
    if let Some(path) = &state.path {
        let text = report(bounds, &nodes, &findings);
        if text != state.last {
            if let Err(error) = std::fs::write(path, &text) {
                eprintln!("devtools: cannot write {}: {error}", path.display());
            }
            state.last = text;
        }
    }

    let summary = match mode {
        DevView::Off => return,
        DevView::Structure => {
            let map = std::rc::Rc::new(HoverMap {
                window: bounds,
                boxes: nodes
                    .iter()
                    .map(|node| (node.visible, node.layer, node.depth))
                    .collect(),
            });
            let mouse = window.mouse_position();
            let hover = map
                .at(f32::from(mouse.x), f32::from(mouse.y))
                .filter(|_| window.is_window_hovered());
            paint_structure(window, cx, &nodes, hover);
            let moved = map.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
                let (x, y) = (f32::from(event.position.x), f32::from(event.position.y));
                if phase == DispatchPhase::Bubble && moved.at(x, y) != hover {
                    window.refresh();
                }
            });
            window.on_mouse_event(move |_: &MouseExitEvent, phase, window, _| {
                if phase == DispatchPhase::Bubble && hover.is_some() {
                    window.refresh();
                }
            });
            format!("Inspect: structure, {} boxes.", nodes.len())
        }
        DevView::Issues => {
            paint_issues(window, cx, &nodes, &findings);
            format!(
                "Inspect: issues, {} overlapping, {} clipped.",
                findings.overlaps.len(),
                findings.clipped.len(),
            )
        }
    };
    chip(
        window,
        cx,
        ((bounds.l + bounds.r) / 2.0, bounds.b - 8.0),
        (Align::Center, Align::End),
        format!("{summary} F12 switches view."),
        bounds,
    );
}

pub fn overlay(
    view: &mut DiskView,
    _window: &mut Window,
    cx: &mut Context<DiskView>,
) -> AnyElement {
    let mode = view.state.dev_view;
    if mode == DevView::Off && cx.default_global::<Report>().path.is_none() {
        return div().into_any_element();
    }
    div()
        .absolute()
        .inset_0()
        .child(canvas(|_, _, _| {}, move |_, _, window, cx| paint(mode, window, cx)).size_full())
        .into_any_element()
}
