use std::path::Path;

use super::Drawing;
use crate::files::roots::Roots;
use crate::link::change::{WorkerItem, WorkerRun};
use crate::thread::tool_call::ToolCall;

const ON_FILES: [&str; 4] = ["read", "write", "replace", "remove"];

fn shown(roots: &Roots, path: &Path) -> String {
    roots.inside(path).unwrap_or(path).display().to_string()
}

fn shorten(roots: &Roots, what: &mut String) {
    let Some((function, file)) = what.split_once(' ') else {
        return;
    };
    if ON_FILES.contains(&function) {
        *what = format!("{function} {}", shown(roots, Path::new(file)));
    }
}

impl Drawing {
    pub(super) fn path_of(&self, tool: &ToolCall) -> Option<String> {
        if tool.diffs().nth(1).is_some() {
            return None;
        }
        let shown = shown(&self.roots, tool.main_path()?);
        (!tool.title.contains(&shown)).then_some(shown)
    }

    pub(super) fn file_of(&self, tool: &ToolCall) -> Option<String> {
        let file = self.roots.placed(tool.main_path()?);
        Some(file.display().to_string())
    }

    pub(super) fn run_of(&self, tool: &ToolCall) -> Option<Box<WorkerRun>> {
        let mut run = Box::new(WorkerRun::from(tool.run.as_deref()?));
        for item in &mut run.items {
            if let WorkerItem::Refusal { what, .. } = item {
                shorten(&self.roots, what);
            }
        }
        for file in run
            .changes
            .iter_mut()
            .flat_map(|changes| &mut changes.files)
        {
            file.shown = shown(&self.roots, Path::new(&file.path));
        }
        Some(run)
    }
}
