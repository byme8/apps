use crate::link::beside::console::PlannedStep;
use crate::link::change;
use crate::server::event::{PlanStep, StepProgress};
use crate::server::manual::Act;

fn progress(shown: change::StepProgress) -> StepProgress {
    match shown {
        change::StepProgress::Pending => StepProgress::Pending,
        change::StepProgress::InProgress => StepProgress::InProgress,
        change::StepProgress::Completed => StepProgress::Completed,
    }
}

pub fn act(steps: &[PlannedStep]) -> Result<Act, String> {
    let steps = steps.iter().map(|step| PlanStep {
        text: step.text.trim().to_string(),
        progress: progress(step.progress),
    });
    let steps: Vec<PlanStep> = steps.filter(|step| !step.text.is_empty()).collect();
    if steps.is_empty() {
        return Err("Write at least one step first.".to_string());
    }
    Ok(Act::Plan { steps })
}
