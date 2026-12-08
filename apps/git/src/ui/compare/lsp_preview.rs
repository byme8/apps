use std::collections::HashMap;
use std::path::{Path, PathBuf};

use gpui::{AppContext, Context, Subscription, Task};

use super::diff_load::{MAX_BYTES, Roles, highlight};
use super::diff_pane::FileDiffPane;

pub(super) struct FileText {
    pub lines: Vec<String>,
    pub roles: Roles,
}

#[derive(Default)]
pub(super) struct Preview {
    pub cache: HashMap<PathBuf, FileText>,
    pub at: Option<usize>,
    loading: Option<PathBuf>,
    _load: Option<Task<()>>,
    _watch: Option<Subscription>,
}

fn read(path: &Path) -> FileText {
    let text = match std::fs::metadata(path) {
        Ok(m) if m.len() <= MAX_BYTES => std::fs::read_to_string(path).unwrap_or_default(),
        _ => String::new(),
    };
    let roles = highlight(&path.to_string_lossy(), &text);
    FileText {
        lines: text.lines().map(str::to_owned).collect(),
        roles,
    }
}

impl FileDiffPane {
    pub(super) fn lsp_preview_watch(&mut self, cx: &mut Context<Self>) {
        let Some(r) = self.lsp.results.as_mut() else {
            return;
        };
        r.preview._watch = Some(cx.observe(&r.list, |this, _, cx| this.lsp_preview_follow(cx)));
        self.lsp_preview_follow(cx);
    }

    fn lsp_preview_follow(&mut self, cx: &mut Context<Self>) {
        let Some(r) = self.lsp.results.as_mut() else {
            return;
        };
        let at = r.list.read(cx).selected();
        if at == r.preview.at {
            return;
        }
        r.preview.at = at;
        cx.notify();
        let Some(path) = at.and_then(|i| r.found.get(i)).map(|l| l.path.clone()) else {
            return;
        };
        if r.preview.cache.contains_key(&path) || r.preview.loading.as_ref() == Some(&path) {
            return;
        }
        r.preview.loading = Some(path.clone());
        r.preview._load = Some(cx.spawn(async move |this, cx| {
            let from = path.clone();
            let text = cx.background_spawn(async move { read(&from) }).await;
            let _ = this.update(cx, |this, cx| {
                let Some(r) = this.lsp.results.as_mut() else {
                    return;
                };
                if r.preview.loading.as_ref() != Some(&path) {
                    return;
                }
                r.preview.loading = None;
                r.preview.cache.insert(path, text);
                cx.notify();
            });
        }));
    }
}
