use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use egui::{
    Align2, Color32, Context, FontId, Id, Key, LayerId, Modifiers, Painter, Plugin, Pos2, Rect,
    Sense, Stroke, StrokeKind, Ui, WidgetRect, pos2, vec2,
};

pub const MODE_VARIABLE: &str = "UI_KIT_INSPECT";
pub const REPORT_VARIABLE: &str = "UI_KIT_INSPECT_REPORT";

const DEPTH_COLORS: [Color32; 6] = [
    Color32::from_rgb(0x4F, 0xC3, 0xF7),
    Color32::from_rgb(0xBA, 0x68, 0xC8),
    Color32::from_rgb(0x81, 0xC7, 0x84),
    Color32::from_rgb(0xFF, 0xB7, 0x4D),
    Color32::from_rgb(0xF0, 0x62, 0x92),
    Color32::from_rgb(0xFF, 0xF1, 0x76),
];
const OVERLAP_COLOR: Color32 = Color32::from_rgb(0xFF, 0x2B, 0xD6);
const CLIP_COLOR: Color32 = Color32::from_rgb(0x35, 0xD0, 0xFF);
const MARK_COLOR: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
const CHIP_FILL: Color32 = Color32::from_rgba_premultiplied(8, 10, 14, 235);
const CHIP_TEXT: Color32 = Color32::from_rgb(0xF3, 0xF5, 0xF8);

const MIN_OVERLAP: f32 = 1.0;
const TOLERANCE: f32 = 0.5;
const MAX_PARENT_STEPS: usize = 64;
const CHIP_FONT: f32 = 11.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode {
    #[default]
    Off,
    Structure,
    Issues,
}

impl Mode {
    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "off" => Some(Self::Off),
            "structure" => Some(Self::Structure),
            "issues" => Some(Self::Issues),
            _ => None,
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Off => Self::Structure,
            Self::Structure => Self::Issues,
            Self::Issues => Self::Off,
        }
    }
}

pub struct Inspector {
    pub mode: Mode,
    pub toggle_key: Option<Key>,
    pub report_path: Option<PathBuf>,
    last_report: String,
}

impl Default for Inspector {
    fn default() -> Self {
        Self {
            mode: Mode::Off,
            toggle_key: Some(Key::F12),
            report_path: None,
            last_report: String::new(),
        }
    }
}

impl Inspector {
    pub fn from_env() -> Self {
        Self {
            mode: std::env::var(MODE_VARIABLE)
                .ok()
                .and_then(|name| Mode::parse(&name))
                .unwrap_or_default(),
            report_path: std::env::var_os(REPORT_VARIABLE).map(PathBuf::from),
            ..Self::default()
        }
    }

    fn active(&self) -> bool {
        self.mode != Mode::Off || self.report_path.is_some()
    }
}

pub fn install(ctx: &Context) {
    ctx.add_plugin(Inspector::from_env());
}

pub fn set_mode(ctx: &Context, mode: Mode) {
    if let Some(handle) = ctx.plugin_opt::<Inspector>() {
        handle.lock().mode = mode;
    }
}

pub fn mark(ui: &Ui, label: &'static str, rect: Rect) {
    let active = ui.data(|data| data.get_temp::<bool>(store_id()).unwrap_or(false));
    if !active || !ui.is_visible() {
        return;
    }
    let mark = Mark {
        parent: ui.unique_id(),
        layer: ui.layer_id(),
        rect,
        visible: ui.clip_rect().intersect(rect),
        label,
    };
    ui.data_mut(|data| {
        data.get_temp_mut_or_default::<Marks>(store_id())
            .0
            .push(mark);
    });
}

fn store_id() -> Id {
    Id::unique("ui_kit::inspect")
}

#[derive(Clone, Copy)]
struct Mark {
    parent: Id,
    layer: LayerId,
    rect: Rect,
    visible: Rect,
    label: &'static str,
}

#[derive(Clone, Default)]
struct Marks(Vec<Mark>);

struct Node {
    layer: LayerId,
    rect: Rect,
    visible: Rect,
    sense: Sense,
    mark: Option<&'static str>,
    parent: Option<usize>,
    children: Vec<usize>,
    depth: usize,
    number: usize,
}

impl Node {
    fn name(&self) -> String {
        if let Some(label) = self.mark {
            return format!("mark \"{label}\"");
        }
        if !self.children.is_empty() {
            return "ui".to_owned();
        }
        match (self.sense.senses_click(), self.sense.senses_drag()) {
            (true, true) => "leaf click+drag",
            (true, false) => "leaf click",
            (false, true) => "leaf drag",
            (false, false) => "leaf",
        }
        .to_owned()
    }

    fn hidden(&self) -> Hidden {
        if !self.visible.is_positive() {
            return Hidden {
                gone: true,
                ..Hidden::default()
            };
        }
        Hidden {
            gone: false,
            left: self.visible.left() - self.rect.left(),
            above: self.visible.top() - self.rect.top(),
            right: self.rect.right() - self.visible.right(),
            below: self.rect.bottom() - self.visible.bottom(),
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

fn collect(ctx: &Context) -> Vec<Node> {
    let raw: Vec<WidgetRect> = ctx.viewport(|viewport| {
        viewport
            .this_pass
            .widgets
            .layers()
            .flat_map(|(_, widgets)| widgets.iter().copied())
            .collect()
    });
    let marks = ctx
        .data(|data| data.get_temp::<Marks>(store_id()))
        .unwrap_or_default();

    let by_id: HashMap<Id, usize> = raw
        .iter()
        .enumerate()
        .map(|(index, widget)| (widget.id, index))
        .collect();
    let mut slots: Vec<Option<usize>> = vec![None; raw.len()];
    let mut nodes: Vec<Node> = Vec::new();
    for (index, widget) in raw.iter().enumerate() {
        if widget.visible && widget.rect.is_finite() && widget.rect.is_positive() {
            slots[index] = Some(nodes.len());
            nodes.push(Node {
                layer: widget.layer_id,
                rect: widget.rect,
                visible: widget.interact_rect,
                sense: widget.sense,
                mark: None,
                parent: None,
                children: Vec::new(),
                depth: 0,
                number: 0,
            });
        }
    }

    let nearest_node = |mut id: Id| -> Option<usize> {
        for _ in 0..MAX_PARENT_STEPS {
            let index = *by_id.get(&id)?;
            if let Some(node) = slots[index] {
                return Some(node);
            }
            let next = raw[index].parent_id;
            if next == id {
                return None;
            }
            id = next;
        }
        None
    };
    for (index, widget) in raw.iter().enumerate() {
        if let Some(node) = slots[index]
            && widget.parent_id != widget.id
        {
            nodes[node].parent = nearest_node(widget.parent_id);
        }
    }
    for mark in &marks.0 {
        if mark.rect.is_finite() && mark.rect.is_positive() {
            nodes.push(Node {
                layer: mark.layer,
                rect: mark.rect,
                visible: mark.visible,
                sense: Sense::hover(),
                mark: Some(mark.label),
                parent: nearest_node(mark.parent),
                children: Vec::new(),
                depth: 0,
                number: 0,
            });
        }
    }

    for index in 0..nodes.len() {
        if let Some(parent) = nodes[index].parent {
            nodes[parent].children.push(index);
        }
    }
    let mut pending: Vec<(usize, usize)> = (0..nodes.len())
        .rev()
        .filter(|&index| nodes[index].parent.is_none())
        .map(|index| (index, 0))
        .collect();
    let mut number = 0;
    while let Some((index, depth)) = pending.pop() {
        nodes[index].depth = depth;
        nodes[index].number = number;
        number += 1;
        pending.extend(
            nodes[index]
                .children
                .iter()
                .rev()
                .map(|&child| (child, depth + 1)),
        );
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
            .filter(|&child| nodes[child].visible.is_positive())
            .collect();
        shown.sort_by(|&a, &b| nodes[a].visible.top().total_cmp(&nodes[b].visible.top()));
        for (at, &first) in shown.iter().enumerate() {
            let a = nodes[first].visible;
            for &second in &shown[at + 1..] {
                let b = nodes[second].visible;
                if b.top() >= a.bottom() {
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

fn size(rect: Rect) -> String {
    format!("{}x{}", number(rect.width()), number(rect.height()))
}

fn place(rect: Rect) -> String {
    format!(
        "{},{} {}",
        number(rect.left()),
        number(rect.top()),
        size(rect)
    )
}

fn report(ctx: &Context, nodes: &[Node], findings: &Findings) -> String {
    let mut text = String::new();
    let _ = writeln!(text, "window {}", size(ctx.content_rect()));
    let _ = writeln!(text, "overlaps {}", findings.overlaps.len());
    for overlap in &findings.overlaps {
        let (first, second) = (&nodes[overlap.first], &nodes[overlap.second]);
        let _ = writeln!(
            text,
            "  #{} {} and #{} {} share {}",
            first.number,
            first.name(),
            second.number,
            second.name(),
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
                size(node.visible),
                sides.join(", ")
            )
        };
        let _ = writeln!(
            text,
            "  #{} {} {}: {detail}",
            node.number,
            node.name(),
            size(node.rect),
        );
    }
    let _ = writeln!(text, "tree");
    let mut order: Vec<&Node> = nodes.iter().collect();
    order.sort_by_key(|node| node.number);
    for node in order {
        let _ = writeln!(
            text,
            "{}#{} {} {}",
            "  ".repeat(node.depth),
            node.number,
            node.name(),
            place(node.rect),
        );
    }
    text
}

fn chip(painter: &Painter, at: Pos2, anchor: Align2, text: String, bounds: Rect) -> Rect {
    let galley = painter.layout_no_wrap(text, FontId::proportional(CHIP_FONT), CHIP_TEXT);
    let pad = vec2(5.0, 2.0);
    let mut rect = anchor.anchor_size(at, galley.size() + pad * 2.0);
    let shift = vec2(
        (bounds.left() - rect.left()).max(0.0) - (rect.right() - bounds.right()).max(0.0),
        (bounds.top() - rect.top()).max(0.0) - (rect.bottom() - bounds.bottom()).max(0.0),
    );
    rect = rect.translate(shift);
    painter.rect_filled(rect, 3.0, CHIP_FILL);
    painter.galley(rect.min + pad, galley, CHIP_TEXT);
    rect
}

fn paint_structure(ctx: &Context, painter: &Painter, nodes: &[Node]) {
    for node in nodes {
        if !node.visible.is_positive() {
            continue;
        }
        let (color, width) = if node.mark.is_some() {
            (MARK_COLOR.gamma_multiply(0.75), 1.0)
        } else if node.children.is_empty() {
            (
                DEPTH_COLORS[node.depth % DEPTH_COLORS.len()].gamma_multiply(0.45),
                1.0,
            )
        } else {
            (DEPTH_COLORS[node.depth % DEPTH_COLORS.len()], 1.0)
        };
        painter.rect_stroke(
            node.visible,
            0.0,
            Stroke::new(width, color),
            StrokeKind::Inside,
        );
    }

    let Some(pointer) = ctx.pointer_hover_pos() else {
        return;
    };
    let layer = ctx.layer_id_at(pointer);
    let hovered = nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| node.visible.contains(pointer) && Some(node.layer) == layer)
        .max_by(|(_, a), (_, b)| {
            a.depth
                .cmp(&b.depth)
                .then(b.visible.area().total_cmp(&a.visible.area()))
        })
        .map(|(index, _)| index);
    if let Some(index) = hovered {
        paint_measure(ctx, painter, nodes, index);
    }
}

fn paint_measure(ctx: &Context, painter: &Painter, nodes: &[Node], index: usize) {
    let node = &nodes[index];
    let me = node.visible;
    let color = DEPTH_COLORS[node.depth % DEPTH_COLORS.len()];
    let bounds = ctx.content_rect();
    painter.rect_filled(me, 0.0, color.gamma_multiply(0.18));
    painter.rect_stroke(me, 0.0, Stroke::new(2.0, color), StrokeKind::Inside);

    if let Some(parent) = node.parent {
        let around = nodes[parent].visible;
        let siblings: Vec<Rect> = nodes[parent]
            .children
            .iter()
            .filter(|&&child| child != index)
            .map(|&child| nodes[child].visible)
            .filter(Rect::is_positive)
            .collect();
        let beside = |rect: &&Rect| rect.top() < me.bottom() && rect.bottom() > me.top();
        let stacked = |rect: &&Rect| rect.left() < me.right() && rect.right() > me.left();
        let left = siblings
            .iter()
            .filter(beside)
            .map(Rect::right)
            .filter(|&edge| edge <= me.left() + TOLERANCE)
            .fold(around.left(), f32::max);
        let right = siblings
            .iter()
            .filter(beside)
            .map(Rect::left)
            .filter(|&edge| edge >= me.right() - TOLERANCE)
            .fold(around.right(), f32::min);
        let top = siblings
            .iter()
            .filter(stacked)
            .map(Rect::bottom)
            .filter(|&edge| edge <= me.top() + TOLERANCE)
            .fold(around.top(), f32::max);
        let bottom = siblings
            .iter()
            .filter(stacked)
            .map(Rect::top)
            .filter(|&edge| edge >= me.bottom() - TOLERANCE)
            .fold(around.bottom(), f32::min);

        let center = me.center();
        let gaps = [
            (pos2(left, center.y), pos2(me.left(), center.y)),
            (pos2(me.right(), center.y), pos2(right, center.y)),
            (pos2(center.x, top), pos2(center.x, me.top())),
            (pos2(center.x, me.bottom()), pos2(center.x, bottom)),
        ];
        for (from, to) in gaps {
            let gap = from.distance(to);
            if gap > TOLERANCE && (to.x >= from.x && to.y >= from.y) {
                painter.line_segment([from, to], Stroke::new(1.0, CHIP_TEXT));
                chip(
                    painter,
                    from + (to - from) / 2.0,
                    Align2::CENTER_CENTER,
                    number(gap),
                    bounds,
                );
            }
        }
    }

    chip(
        painter,
        me.left_top() - vec2(0.0, 2.0),
        Align2::LEFT_BOTTOM,
        format!(
            "#{} {}  {} × {}",
            node.number,
            node.name(),
            number(node.rect.width()),
            number(node.rect.height()),
        ),
        bounds,
    );
}

fn paint_issues(ctx: &Context, painter: &Painter, nodes: &[Node], findings: &Findings) {
    let bounds = ctx.content_rect();
    for (index, hidden) in &findings.clipped {
        let node = &nodes[*index];
        if hidden.gone {
            continue;
        }
        let shown = node.visible;
        painter.rect_stroke(shown, 0.0, Stroke::new(1.5, CLIP_COLOR), StrokeKind::Inside);
        for (side, amount) in hidden.sides() {
            let (at, anchor) = match side {
                "left" => (shown.left_center() + vec2(4.0, 0.0), Align2::LEFT_CENTER),
                "right" => (shown.right_center() - vec2(4.0, 0.0), Align2::RIGHT_CENTER),
                "above" => (shown.center_top() + vec2(0.0, 4.0), Align2::CENTER_TOP),
                _ => (
                    shown.center_bottom() - vec2(0.0, 4.0),
                    Align2::CENTER_BOTTOM,
                ),
            };
            let rect = chip(
                painter,
                at,
                anchor,
                format!("{} hidden {side}", number(amount)),
                bounds,
            );
            painter.rect_stroke(rect, 3.0, Stroke::new(1.0, CLIP_COLOR), StrokeKind::Inside);
        }
    }
    for overlap in &findings.overlaps {
        for index in [overlap.first, overlap.second] {
            painter.rect_stroke(
                nodes[index].visible,
                0.0,
                Stroke::new(1.5, OVERLAP_COLOR),
                StrokeKind::Inside,
            );
        }
        painter.rect_filled(overlap.area, 0.0, OVERLAP_COLOR.gamma_multiply(0.45));
        let rect = chip(
            painter,
            overlap.area.left_top(),
            Align2::LEFT_BOTTOM,
            format!(
                "overlap {} × {}",
                number(overlap.area.width()),
                number(overlap.area.height()),
            ),
            bounds,
        );
        painter.rect_stroke(
            rect,
            3.0,
            Stroke::new(1.0, OVERLAP_COLOR),
            StrokeKind::Inside,
        );
    }
}

impl Plugin for Inspector {
    fn debug_name(&self) -> &'static str {
        "ui_kit::inspect"
    }

    fn on_begin_pass(&mut self, ui: &mut Ui) {
        if let Some(key) = self.toggle_key
            && ui.input_mut(|input| input.consume_key(Modifiers::NONE, key))
        {
            self.mode = self.mode.next();
        }
        let active = self.active();
        ui.data_mut(|data| {
            data.insert_temp(store_id(), active);
            data.insert_temp(store_id(), Marks::default());
        });
    }

    fn on_end_pass(&mut self, ui: &mut Ui) {
        if !self.active() {
            return;
        }
        let ctx = ui.ctx().clone();
        let nodes = collect(&ctx);
        let findings = find(&nodes);

        if let Some(path) = &self.report_path {
            let text = report(&ctx, &nodes, &findings);
            if text != self.last_report {
                if let Err(error) = std::fs::write(path, &text) {
                    eprintln!("ui_kit::inspect: cannot write {}: {error}", path.display());
                }
                self.last_report = text;
            }
        }

        let painter = ctx.debug_painter();
        let summary = match self.mode {
            Mode::Off => return,
            Mode::Structure => {
                paint_structure(&ctx, &painter, &nodes);
                format!("Inspect: structure, {} boxes.", nodes.len())
            }
            Mode::Issues => {
                paint_issues(&ctx, &painter, &nodes, &findings);
                format!(
                    "Inspect: issues, {} overlapping, {} clipped.",
                    findings.overlaps.len(),
                    findings.clipped.len(),
                )
            }
        };
        let hint = match self.toggle_key {
            Some(key) => format!("{summary} {} switches view.", key.name()),
            None => summary,
        };
        let bounds = ctx.content_rect();
        chip(
            &painter,
            bounds.center_bottom() - vec2(0.0, 8.0),
            Align2::CENTER_BOTTOM,
            hint,
            bounds,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(rect: Rect, visible: Rect, parent: Option<usize>) -> Node {
        Node {
            layer: LayerId::background(),
            rect,
            visible,
            sense: Sense::hover(),
            mark: None,
            parent,
            children: Vec::new(),
            depth: 0,
            number: 0,
        }
    }

    fn tree(mut nodes: Vec<Node>) -> Vec<Node> {
        for index in 0..nodes.len() {
            if let Some(parent) = nodes[index].parent {
                nodes[parent].children.push(index);
            }
        }
        nodes
    }

    fn rect(left: f32, top: f32, width: f32, height: f32) -> Rect {
        Rect::from_min_size(pos2(left, top), vec2(width, height))
    }

    #[test]
    fn siblings_that_partly_cover_each_other_are_reported() {
        let root = rect(0.0, 0.0, 200.0, 200.0);
        let nodes = tree(vec![
            node(root, root, None),
            node(
                rect(0.0, 0.0, 100.0, 40.0),
                rect(0.0, 0.0, 100.0, 40.0),
                Some(0),
            ),
            node(
                rect(80.0, 30.0, 100.0, 40.0),
                rect(80.0, 30.0, 100.0, 40.0),
                Some(0),
            ),
        ]);
        let findings = find(&nodes);
        assert_eq!(findings.overlaps.len(), 1);
        assert_eq!(findings.overlaps[0].area, rect(80.0, 30.0, 20.0, 10.0));
        assert!(findings.clipped.is_empty());
    }

    // TEST_POINT: a hit area drawn behind its own content (a draggable title bar under its buttons) is layering, not a defect.
    #[test]
    fn a_sibling_inside_another_is_not_an_overlap() {
        let root = rect(0.0, 0.0, 200.0, 200.0);
        let nodes = tree(vec![
            node(root, root, None),
            node(
                rect(0.0, 0.0, 200.0, 40.0),
                rect(0.0, 0.0, 200.0, 40.0),
                Some(0),
            ),
            node(
                rect(150.0, 0.0, 46.0, 40.0),
                rect(150.0, 0.0, 46.0, 40.0),
                Some(0),
            ),
        ]);
        assert!(find(&nodes).overlaps.is_empty());
    }

    // TEST_POINT: every row of a scrolled list is cut off too; only the list itself is worth reporting.
    #[test]
    fn clipped_content_is_reported_once_at_its_outermost_box() {
        let root = rect(0.0, 0.0, 200.0, 100.0);
        let nodes = tree(vec![
            node(root, root, None),
            node(rect(0.0, -50.0, 200.0, 400.0), root, Some(0)),
            node(rect(0.0, 300.0, 200.0, 26.0), Rect::NOTHING, Some(1)),
        ]);
        let findings = find(&nodes);
        assert_eq!(findings.clipped.len(), 1);
        let (index, hidden) = findings.clipped[0];
        assert_eq!(index, 1);
        assert_eq!((hidden.above, hidden.below), (50.0, 250.0));
        assert!(findings.overlaps.is_empty());
    }
}
