use std::path::Path;

use gpui::Context;

use super::ops_ui::{Outcome, message};
use super::shell::Shell;
use crate::git::ops::{self, PullMode};

pub fn execute(repo: &Path, mode: PullMode) -> Outcome {
    let how = match mode {
        PullMode::FastForward => "fast-forward",
        PullMode::Rebase => "rebase",
        PullMode::Merge => "merge",
    };
    match ops::pull_range(repo, mode) {
        Ok(range) => Outcome::Pulled(format!("Pulled with {how}."), range),
        Err(e) => Outcome::Failed(message(e)),
    }
}

impl Shell {
    pub(super) fn pulled(
        &mut self,
        text: String,
        range: Option<(String, String)>,
        cx: &mut Context<Self>,
    ) {
        self.ops.note = Some((text, false));
        if range.is_some() {
            self.launch.compare = range;
            self.launch.compare_labels = Some(("Local".into(), "Incoming".into()));
            cx.notify();
        }
    }
}
