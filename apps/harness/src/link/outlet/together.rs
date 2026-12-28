use super::only::Only;
use crate::link::around::together::{Finding, Reach};
use crate::link::change::Change;

#[derive(Default)]
pub struct Together {
    pub finding: Finding,
    pub reach: Option<Reach>,
}

#[derive(Default)]
pub struct Sent {
    finding: Only<Finding>,
    reach: Only<Option<Reach>>,
}

impl Sent {
    pub fn changes(&mut self, now: &Together) -> Vec<Change> {
        let finding = self.finding.changed(&now.finding);
        let reach = self.reach.changed(&now.reach);
        let changes = [
            finding.map(|finding| Change::Finding { finding }),
            reach.map(|reach| Change::Reach { reach }),
        ];
        changes.into_iter().flatten().collect()
    }
}
