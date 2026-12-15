use gpui::{AppContext, Context, Entity, Window};

use super::changes::LeftMode;
use super::changes_diff::sources;
use super::compare::{FileDiffPane, PaneEvent};
use super::shell::Shell;
use super::tabs::{EditorTab, Shown, TabKey};

pub(super) fn is_dirty(t: &EditorTab, app: &gpui::App) -> bool {
    t.pane.as_ref().is_some_and(|p| p.read(app).is_dirty(app))
}

impl Shell {
    pub fn open_tab(&mut self, key: TabKey, preview: bool, cx: &mut Context<Self>) {
        let tab = EditorTab::new(key, preview);
        let app: &gpui::App = cx;
        self.changes.tabs.open(tab, |t| !is_dirty(t, app));
        self.tab_changed(cx);
    }

    pub fn open_tab_at(&mut self, rel: String, line: u32, offset: usize, cx: &mut Context<Self>) {
        self.open_tab(TabKey::File(rel), true, cx);
        let tabs = &mut self.changes.tabs;
        if let Some(tab) = tabs.active.and_then(|i| tabs.list.get_mut(i)) {
            tab.reveal = Some((line, offset));
        }
        cx.notify();
    }

    pub fn activate_tab(&mut self, i: usize, cx: &mut Context<Self>) {
        self.changes.tabs.activate(i);
        self.tab_changed(cx);
    }

    pub fn keep_tab(&mut self, key: &TabKey, cx: &mut Context<Self>) {
        let tabs = &mut self.changes.tabs;
        if let Some(i) = tabs.find(key) {
            tabs.list[i].preview = false;
            self.persist_tabs(cx);
            cx.notify();
        }
    }

    pub fn pin_tab(&mut self, i: usize, pinned: bool, cx: &mut Context<Self>) {
        self.changes.tabs.set_pinned(i, pinned);
        self.persist_tabs(cx);
        cx.notify();
    }

    pub(super) fn tab_changed(&mut self, cx: &mut Context<Self>) {
        if let Some(key) = self.changes.tabs.active_key() {
            self.changes.tabs.nav.visit(key);
        }
        self.sync_left_to_tab(cx);
        self.persist_tabs(cx);
        cx.notify();
    }

    pub fn sync_left_to_tab(&mut self, cx: &mut Context<Self>) {
        let Some(key) = self.changes.tabs.active_key() else {
            return;
        };
        match (self.changes.mode, &key) {
            (LeftMode::History, TabKey::Step(f)) => self.reveal_step(f.step, &f.path),
            (LeftMode::Changes, TabKey::Diff(k)) => self.reveal_change(k.clone()),
            (LeftMode::Changes, TabKey::File(path)) => {
                let found = self
                    .changes
                    .file_keys()
                    .into_iter()
                    .find(|k| k.path == *path);
                if let Some(k) = found {
                    self.reveal_change(k);
                }
            }
            (LeftMode::Files, key) if self.files.sel.as_deref() != Some(key.path()) => {
                self.follow_file(Some(key.path().to_owned()), cx);
            }
            _ => {}
        }
    }

    fn reveal_change(&mut self, key: super::changes::RowKey) {
        if let Some(i) = self.changes.row_of(&key) {
            self.changes.list.scroll_to_reveal_item(i);
        }
        self.changes.sel = Some(key);
    }

    pub fn reload_tabs(&mut self, cx: &mut Context<Self>) {
        let active = self.changes.tabs.active;
        for (i, tab) in self.changes.tabs.list.iter_mut().enumerate() {
            match (&tab.pane, Some(i) == active) {
                (Some(pane), true) => pane.update(cx, |p, cx| p.reload(cx)),
                (Some(_), false) => tab.stale = true,
                (None, _) => {}
            }
        }
    }

    pub fn active_tab_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else {
            return;
        };
        let Some(i) = self.changes.tabs.active else {
            return;
        };
        if self.changes.tabs.list[i].pane.is_none() {
            let pane = cx.new(|cx| {
                let mut pane = FileDiffPane::new(repo.clone(), window, cx);
                pane.tabbed = true;
                pane
            });
            cx.subscribe(&pane, |shell, pane, e: &PaneEvent, cx| {
                shell.on_tab_pane(pane, e, cx)
            })
            .detach();
            self.changes.tabs.list[i].pane = Some(pane);
        }
        let want = match &self.changes.tabs.list[i].key {
            TabKey::File(_) => Some(Shown::File),
            TabKey::Diff(k) => self
                .changes
                .entry(k)
                .map(|e| Shown::Diff(k.clone(), e.clone())),
            TabKey::Step(file) => Some(Shown::Step(file.clone())),
        };
        let tab = &mut self.changes.tabs.list[i];
        let Some(pane) = tab.pane.clone() else {
            return;
        };
        let reveal = tab.reveal.take();
        let stale = std::mem::take(&mut tab.stale);
        if let (Some((line, offset)), TabKey::File(rel)) = (reveal, &tab.key) {
            tab.shown = Some(Shown::File);
            let path = repo.join(rel);
            return pane.update(cx, |p, cx| p.open_at(&path, line, offset, cx));
        }
        if want == tab.shown || (want.is_none() && pane.read(cx).is_dirty(cx)) {
            if stale {
                pane.update(cx, |p, cx| p.reload(cx));
            }
            return;
        }
        tab.shown = want.clone();
        let path = tab.key.path().to_owned();
        pane.update(cx, |p, cx| match want {
            None => p.clear(cx),
            Some(Shown::File) => p.show_file(path, cx),
            Some(Shown::Step(f)) => {
                let caption = format!("Before {} → after", f.time);
                p.show_sources(f.old, f.new, path, None, &caption, cx);
            }
            Some(Shown::Diff(key, e)) => {
                let (old, new, caption) = sources(&key, &e);
                let renamed = e
                    .old_path
                    .clone()
                    .filter(|_| key.group == super::changes::Group::Staged);
                p.show_sources(old, new, e.path.clone(), renamed, caption, cx);
            }
        });
    }

    fn on_tab_pane(&mut self, pane: Entity<FileDiffPane>, e: &PaneEvent, cx: &mut Context<Self>) {
        let at = self
            .changes
            .tabs
            .list
            .iter()
            .position(|t| t.pane.as_ref() == Some(&pane));
        let Some(i) = at else {
            return;
        };
        match e {
            PaneEvent::EditUnstaged(path) => {
                let key = super::changes::RowKey {
                    group: super::changes::Group::Changes,
                    path: path.clone(),
                };
                self.changes.tabs.list[i].preview = false;
                let app: &gpui::App = cx;
                self.changes
                    .tabs
                    .rekey(i, TabKey::Diff(key), |t| is_dirty(t, app));
                self.tab_changed(cx);
                self.refresh(cx);
            }
            PaneEvent::Open { path, line, offset } => {
                let from = &mut self.changes.tabs.list[i];
                from.preview = false;
                let from = from.key.clone();
                self.changes.tabs.back.push(from);
                self.open_tab_at(path.clone(), *line, *offset, cx);
            }
            PaneEvent::Back => {
                while let Some(key) = self.changes.tabs.back.pop() {
                    if let Some(at) = self.changes.tabs.find(&key) {
                        return self.activate_tab(at, cx);
                    }
                }
                pane.update(cx, |p, cx| p.no_earlier_location(cx));
            }
        }
    }
}
