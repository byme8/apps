use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use futures::StreamExt;
use gpui::{App, AppContext, Context, Global, Task};

use super::shell::Shell;
use crate::lsp::Hub;
use crate::lsp_state;
use crate::state_file::Loaded;

const STATUS_COALESCE: Duration = Duration::from_millis(300);

static NEXT_HUB: AtomicU64 = AtomicU64::new(1);

#[derive(Default)]
pub struct LspGlobal {
    pub root: Option<PathBuf>,
    pub canonical: Option<PathBuf>,
    pub enabled: bool,
    pub hub: Option<Arc<Hub>>,
    pub hub_id: u64,
    toggled: bool,
    _watch: Option<Task<()>>,
}

impl Global for LspGlobal {}

pub struct LiveHub {
    pub id: u64,
    pub hub: Arc<Hub>,
}

fn global_for<'a>(repo: &Path, cx: &'a App) -> Option<&'a LspGlobal> {
    cx.try_global::<LspGlobal>()
        .filter(|g| g.root.as_deref() == Some(repo))
}

pub fn hub_for(repo: &Path, cx: &App) -> Option<LiveHub> {
    let g = global_for(repo, cx)?;
    Some(LiveHub {
        id: g.hub_id,
        hub: g.hub.clone()?,
    })
}

pub fn canonical_root(repo: &Path, cx: &App) -> Option<PathBuf> {
    global_for(repo, cx)?.canonical.clone()
}

impl Shell {
    pub fn lsp_enabled(&self, cx: &App) -> bool {
        cx.try_global::<LspGlobal>()
            .is_some_and(|g| g.enabled && g.root.is_some() && g.root.as_ref() == self.repo.as_ref())
    }

    pub fn sync_lsp(&mut self, cx: &mut Context<Self>) {
        let current = cx.try_global::<LspGlobal>().and_then(|g| g.root.clone());
        if current == self.repo {
            return;
        }
        cx.set_global(LspGlobal {
            root: self.repo.clone(),
            ..LspGlobal::default()
        });
        let Some(root) = self.repo.clone() else {
            return;
        };
        let dir = self.state_dir.clone();
        let task = cx.background_spawn({
            let root = root.clone();
            async move {
                let canonical = std::fs::canonicalize(&root).ok();
                (canonical, dir.map(|dir| lsp_state::load(&dir, &root)))
            }
        });
        cx.spawn(async move |this, cx| {
            let (canonical, loaded) = task.await;
            let _ = this.update(cx, |shell, cx| {
                let Some(toggled) = global_for(&root, cx).map(|g| g.toggled) else {
                    return;
                };
                cx.global_mut::<LspGlobal>().canonical = canonical;
                match loaded {
                    Some(Ok(Loaded { value: true, .. })) if !toggled => shell.set_lsp(true, cx),
                    Some(Ok(Loaded {
                        note: Some(note), ..
                    })) => {
                        shell.ops.note = Some((note, true));
                        cx.notify();
                    }
                    _ => {}
                }
            });
        })
        .detach();
    }

    pub fn toggle_lsp(&mut self, cx: &mut Context<Self>) {
        let on = !self.lsp_enabled(cx);
        self.set_lsp(on, cx);
        let (Some(dir), Some(root)) = (self.state_dir.clone(), self.repo.clone()) else {
            return;
        };
        cx.global_mut::<LspGlobal>().toggled = true;
        let ticket = lsp_state::save_ticket(&root);
        let task = cx.background_spawn(async move { lsp_state::save(&dir, &root, on, ticket) });
        cx.spawn(async move |this, cx| {
            let saved = task.await;
            let _ = this.update(cx, |shell, cx| {
                match saved {
                    Ok(None) => return,
                    Ok(Some(note)) => shell.ops.note = Some((note, true)),
                    Err(e) => shell.ops.note = Some((format!("LSP setting not saved: {e}"), true)),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn set_lsp(&mut self, on: bool, cx: &mut Context<Self>) {
        let Some(root) = self.repo.clone() else {
            return;
        };
        let hub = on.then(|| Arc::new(Hub::new(root.clone())));
        let watch = hub.as_ref().map(|hub| {
            let mut changes = hub.watch();
            cx.spawn(async move |this, cx| {
                while changes.next().await.is_some() {
                    cx.background_executor().timer(STATUS_COALESCE).await;
                    while changes.try_recv().is_ok() {}
                    if this.update(cx, |_, cx| cx.notify()).is_err() {
                        break;
                    }
                }
            })
        });
        let g = cx.default_global::<LspGlobal>();
        if g.root.as_ref() != Some(&root) {
            *g = LspGlobal::default();
        }
        g.root = Some(root);
        g.enabled = on;
        g.hub = hub;
        g.hub_id = NEXT_HUB.fetch_add(1, Ordering::Relaxed);
        g._watch = watch;
        cx.refresh_windows();
    }
}
