use std::collections::HashMap;
use std::path::{Path, PathBuf};

use gpui::{AppContext, Context, Subscription, Task};

use super::diff_load::{MAX_BYTES, Roles, highlight};
use super::diff_pane::FileDiffPane;

pub struct FileText {
    pub lines: Vec<String>,
    pub roles: Roles,
}

#[derive(Default)]
pub struct Preview {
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

impl Preview {
    pub fn load<T: 'static>(
        &mut self,
        path: PathBuf,
        slot: fn(&mut T) -> Option<&mut Preview>,
        cx: &mut Context<T>,
    ) {
        if self.cache.contains_key(&path) || self.loading.as_ref() == Some(&path) {
            return;
        }
        self.loading = Some(path.clone());
        self._load = Some(cx.spawn(async move |this, cx| {
            let from = path.clone();
            let text = cx.background_spawn(async move { read(&from) }).await;
            let _ = this.update(cx, |this, cx| {
                let Some(preview) = slot(this) else {
                    return;
                };
                if preview.loading.as_ref() != Some(&path) {
                    return;
                }
                preview.loading = None;
                preview.cache.insert(path, text);
                cx.notify();
            });
        }));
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
        r.preview.load(
            path,
            |this: &mut Self| this.lsp.results.as_mut().map(|r| &mut r.preview),
            cx,
        );
    }
}
