use gpui::Context;

use super::shell::Shell;

impl Shell {
    pub(super) fn follow_file(&mut self, rel: Option<String>, cx: &mut Context<Self>) {
        self.files.sel = rel.clone();
        self.files.reveal = rel.clone();
        let Some(rel) = rel else {
            return cx.notify();
        };
        let mut dir = String::new();
        let mut ignored = false;
        let parents: Vec<&str> = rel.split('/').collect();
        for part in &parents[..parents.len().saturating_sub(1)] {
            dir = if dir.is_empty() {
                (*part).to_owned()
            } else {
                format!("{dir}/{part}")
            };
            ignored = ignored
                || self
                    .files
                    .dirs
                    .values()
                    .flatten()
                    .any(|e| e.rel == dir && e.ignored);
            self.files.open.insert(dir.clone());
            if !self.files.dirs.contains_key(&dir) {
                self.load_dir(dir.clone(), ignored, cx);
            }
        }
        self.files.rebuild();
        self.files.reveal_pending();
        cx.notify();
    }
}
