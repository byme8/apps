use gpui::SharedString;

use super::rect::Rect;
use super::{MIN_OVERLAP, TOLERANCE};
use ui_kit_gpui::inspect::InspectEntry;

pub(super) struct Node {
    pub(super) label: SharedString,
    pub(super) mark: bool,
    pub(super) layer: usize,
    pub(super) rect: Rect,
    pub(super) visible: Rect,
    pub(super) parent: Option<usize>,
    pub(super) children: Vec<usize>,
    pub(super) depth: usize,
}

impl Node {
    pub(super) fn name(&self) -> String {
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
pub(super) struct Hidden {
    pub(super) gone: bool,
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

    pub(super) fn sides(&self) -> impl Iterator<Item = (&'static str, f32)> {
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

pub(super) struct Overlap {
    pub(super) first: usize,
    pub(super) second: usize,
    pub(super) area: Rect,
}

pub(super) struct Findings {
    pub(super) overlaps: Vec<Overlap>,
    pub(super) clipped: Vec<(usize, Hidden)>,
}

pub(super) fn collect(entries: &[InspectEntry]) -> Vec<Node> {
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

pub(super) fn find(nodes: &[Node]) -> Findings {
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
