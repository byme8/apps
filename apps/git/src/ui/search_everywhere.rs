use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{AppContext, Context, Entity, FocusHandle, SharedString, Subscription, Task, Window};
use ui_kit_gpui::double_tap::{DoubleTap, TapKey};
use ui_kit_gpui::search_panel::{SearchPanel, SearchPanelEvent};

use super::compare::Preview;
use super::search_actions::shortcut_labels;
use super::search_symbols::SymbolHits;
use super::shell::Shell;
use crate::git::file_list::work_tree_files;
use crate::git::folder_files::folder_files;
use crate::lsp::{ServerKind, Symbol};

pub const SCOPES: [&str; 4] = ["All", "Files", "Symbols", "Actions"];
pub const SCOPE_ALL: usize = 0;
pub const SCOPE_FILES: usize = 1;
pub const SCOPE_SYMBOLS: usize = 2;
pub const SCOPE_ACTIONS: usize = 3;

#[derive(Clone)]
pub enum Hit {
    File(String),
    Symbol(Symbol),
    Action(usize),
}

#[derive(Default)]
pub struct FileCache {
    pub repo: Option<PathBuf>,
    pub list: Arc<Vec<String>>,
    pub kinds: Vec<ServerKind>,
    pub fresh: bool,
    pub error: Option<SharedString>,
    _task: Option<Task<()>>,
}

pub struct SearchState {
    pub open: Option<SearchAll>,
    pub files: FileCache,
    pub tap: Rc<RefCell<DoubleTap>>,
}

impl Default for SearchState {
    fn default() -> Self {
        SearchState {
            open: None,
            files: FileCache::default(),
            tap: Rc::new(RefCell::new(DoubleTap::new(TapKey::Shift))),
        }
    }
}

pub struct SearchAll {
    pub panel: Entity<SearchPanel>,
    pub hits: Vec<Hit>,
    pub files: Vec<String>,
    pub files_for: Option<String>,
    pub symbols: SymbolHits,
    pub actions: Vec<usize>,
    pub action_keys: Vec<String>,
    pub shown_for: Option<(String, usize)>,
    pub generation: u64,
    pub preview: Preview,
    pub opener: Option<FocusHandle>,
    pub _rank: Option<Task<()>>,
    pub _symbols: Option<Task<()>>,
    pub _resolve: Option<Task<()>>,
    pub _choose: Option<Task<()>>,
    _events: Subscription,
}

impl Shell {
    pub fn toggle_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.chrome.search.open.is_some() {
            return self.close_search(window, cx);
        }
        if self.repo.is_none() || self.busy() || !self.chords_live() {
            return;
        }
        let opener = window.focused(cx);
        let action_keys = shortcut_labels(window);
        let scopes = SCOPES.map(SharedString::from);
        let panel = cx.new(|cx| SearchPanel::new("Search files, symbols and actions", scopes, cx));
        let events = cx.subscribe_in(&panel, window, Self::on_search_event);
        panel.update(cx, |p, cx| p.focus(window, cx));
        self.chrome.search.open = Some(SearchAll {
            panel,
            hits: Vec::new(),
            files: Vec::new(),
            files_for: None,
            symbols: SymbolHits::default(),
            actions: Vec::new(),
            action_keys,
            shown_for: None,
            generation: 0,
            preview: Preview::default(),
            opener,
            _rank: None,
            _symbols: None,
            _resolve: None,
            _choose: None,
            _events: events,
        });
        self.ensure_file_list(cx);
        self.search_refresh(cx);
    }

    pub fn open_search_actions(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.chrome.search.open.is_none() {
            self.toggle_search(window, cx);
        }
        if let Some(open) = &self.chrome.search.open {
            open.panel
                .update(cx, |p, cx| p.set_scope(SCOPE_ACTIONS, cx));
        }
    }

    fn on_search_event(
        &mut self,
        _: &Entity<SearchPanel>,
        e: &SearchPanelEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match *e {
            SearchPanelEvent::Query | SearchPanelEvent::Scope(_) => self.search_refresh(cx),
            SearchPanelEvent::Highlight(at) => self.search_highlight(at, cx),
            SearchPanelEvent::Chosen(at) => self.search_choose(at, window, cx),
            SearchPanelEvent::Dismissed => self.close_search(window, cx),
        }
    }

    pub fn close_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(open) = self.chrome.search.open.take() {
            self.return_focus(open.opener, window, cx);
        }
        cx.notify();
    }

    pub fn search_files_changed(&mut self, cx: &mut Context<Self>) {
        self.chrome.search.files.fresh = false;
        self.chrome.search.files._task = None;
        if self.chrome.search.open.is_some() {
            self.ensure_file_list(cx);
        }
    }

    fn ensure_file_list(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else {
            return;
        };
        let plain = self.plain_folder();
        let cache = &mut self.chrome.search.files;
        if cache.repo.as_ref() != Some(&repo) {
            *cache = FileCache {
                repo: Some(repo.clone()),
                ..FileCache::default()
            };
        } else if cache.fresh || cache._task.is_some() {
            return;
        }
        let listing = cx.background_spawn({
            let repo = repo.clone();
            async move {
                let files = if plain {
                    folder_files(&repo)
                } else {
                    work_tree_files(&repo)?
                };
                let mut kinds: Vec<ServerKind> = Vec::new();
                for kind in files
                    .iter()
                    .filter_map(|f| ServerKind::for_path(f.as_ref()))
                {
                    if !kinds.contains(&kind) {
                        kinds.push(kind);
                    }
                }
                Ok::<_, crate::git::cmd::GitError>((files, kinds))
            }
        });
        cache._task = Some(cx.spawn(async move |this, cx| {
            let listed = listing.await;
            let _ = this.update(cx, |shell, cx| {
                let cache = &mut shell.chrome.search.files;
                if cache.repo.as_ref() != Some(&repo) {
                    return;
                }
                cache._task = None;
                cache.fresh = true;
                match listed {
                    Ok((files, kinds)) => {
                        cache.list = Arc::new(files);
                        cache.kinds = kinds;
                        cache.error = None;
                    }
                    Err(e) => cache.error = Some(e.to_string().into()),
                }
                shell.search_refresh(cx);
            });
        }));
    }
}
