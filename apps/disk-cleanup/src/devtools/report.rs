use std::fmt::Write as _;
use std::path::PathBuf;

use gpui::Global;

use super::nodes::{Findings, Node};
use super::rect::Rect;
use ui_kit_gpui::inspect::REPORT_VARIABLE;

pub(super) struct Report {
    pub(super) path: Option<PathBuf>,
    pub(super) last: String,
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

pub(super) fn number(value: f32) -> String {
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

pub(super) fn report(window: Rect, nodes: &[Node], findings: &Findings) -> String {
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
