use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use std::cell::Cell;
use std::rc::Rc;

use futures::StreamExt;
use gpui::{App, AppContext, Bounds, Context, Global, Pixels, Task};

use super::lsp_scope::ScopeModel;
use super::shell::Shell;
use crate::lsp::Hub;
use crate::lsp_state::{self, Change};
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
    pub scopes: ScopeModel,
    pub button: Rc<Cell<Option<Bounds<Pixels>>>>,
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
                let g = cx.global_mut::<LspGlobal>();
                g.canonical = canonical;
                if let Some(Ok(Loaded { value, .. })) = &loaded {
                    g.scopes.merge_saved(value);
                    if let Some(hub) = g.hub.clone() {
                        g.scopes.apply_all(&hub);
                    }
                }
                match loaded {
                    Some(Ok(Loaded { value, .. })) if value.enabled && !toggled => {
                        shell.set_lsp(true, cx)
                    }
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
        if self.repo.is_none() {
            return;
        }
        cx.global_mut::<LspGlobal>().toggled = true;
        self.save_lsp(Change::Enabled(on), cx);
    }

    fn set_lsp(&mut self, on: bool, cx: &mut Context<Self>) {
        let Some(root) = self.repo.clone() else {
            return;
        };
        let hub = on.then(|| Arc::new(Hub::new(root.clone())));
        if on {
            self.discover_lsp_projects(root.clone(), cx);
        }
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
        if let Some(hub) = &hub {
            g.scopes.apply_all(hub);
        }
        g.enabled = on;
        g.hub = hub;
        g.hub_id = NEXT_HUB.fetch_add(1, Ordering::Relaxed);
        g._watch = watch;
        cx.refresh_windows();
    }
}
