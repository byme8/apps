use super::only::Only;
use super::{around, composing, together};
use crate::link::around::large::Large;
use crate::link::beside::terminal::TerminalPanel;
use crate::link::change::Change;
use crate::link::limits::AllLimits;

#[derive(Default)]
pub struct Parts {
    pub together: together::Together,
    pub large: Option<Large>,
    pub around: around::Around,
    pub composing: composing::Composing,
    pub limits: AllLimits,
    pub panel: Option<TerminalPanel>,
    pub panel_height: Option<u32>,
}

#[derive(Default)]
pub struct Sent {
    together: together::Sent,
    large: Only<Option<Large>>,
    around: around::Sent,
    composing: composing::Sent,
    limits: Only<AllLimits>,
    panel: Only<(Option<TerminalPanel>, Option<u32>)>,
}

impl Sent {
    pub fn changes(&mut self, now: &Parts) -> Vec<Change> {
        let mut changes = self.together.changes(&now.together);
        let large = self.large.changed(&now.large);
        changes.extend(large.map(|large| Change::Large { large }));
        changes.extend(self.around.changes(&now.around));
        changes.extend(self.composing.changes(&now.composing));
        let limits = self.limits.changed(&now.limits);
        changes.extend(limits.map(|limits| Change::Limits { limits }));
        let panel = self.panel.changed(&(now.panel.clone(), now.panel_height));
        changes.extend(panel.map(|(panel, height)| Change::Terminal { panel, height }));
        changes
    }
}
