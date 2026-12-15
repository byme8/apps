use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use gpui::{AppContext, Bounds, Context, DismissEvent, Pixels, Window};
use ui_kit_gpui::menu::{ContextMenu, MenuItem};

use super::chrome_state::Anchor;
use super::dialogs::Dialog;
use super::lsp_hub::LspGlobal;
use super::shell::Shell;
use crate::lsp::projects::{self, Choice, Choices, all_label};
use crate::lsp::{Hub, Scope, ServerKind};
use crate::lsp_state::{self, Change, RepoLsp};

const ROOT_FOLDER: &str = "(root)";

#[derive(Clone, Default)]
pub struct ScopeModel {
    pub candidates: Option<Result<Vec<Choices>, String>>,
    pub chosen: HashMap<ServerKind, String>,
    pub touched: HashSet<ServerKind>,
}

impl ScopeModel {
    pub fn merge_saved(&mut self, saved: &RepoLsp) {
        for kind in ServerKind::ALL {
            if self.touched.contains(&kind) {
                continue;
            }
            match saved.scope(kind) {
                Some(path) => self.chosen.insert(kind, path.clone()),
                None => self.chosen.remove(&kind),
            };
        }
    }

    pub fn list(&self, kind: ServerKind) -> Option<&Choices> {
        let all = self.candidates.as_ref()?.as_ref().ok()?;
        all.iter().find(|c| c.kind == kind)
    }

    pub fn current(&self, kind: ServerKind) -> Option<&Choice> {
        let list = self.list(kind)?;
        let saved = self.chosen.get(&kind).and_then(|path| list.find(path));
        saved.or_else(|| list.find(list.default.as_deref()?))
    }

    pub fn value(&self, kind: ServerKind) -> (String, Option<String>) {
        let Some(choice) = self.current(kind) else {
            return (all_label(kind).to_owned(), None);
        };
        let ambiguous = self.list(kind).is_some_and(|l| l.ambiguous(choice));
        (choice.name.clone(), ambiguous.then(|| folder_label(choice)))
    }

    pub fn scope(&self, kind: ServerKind) -> Scope {
        let saved = self.chosen.get(&kind);
        let listed = |path: &&String| self.list(kind).is_some_and(|l| l.find(path).is_some());
        match &self.candidates {
            Some(Ok(_)) => Scope(saved.filter(listed).cloned()),
            Some(Err(_)) | None => Scope(saved.cloned()),
        }
    }

    pub fn apply_all(&self, hub: &Hub) {
        for kind in ServerKind::ALL {
            hub.set_scope(kind, self.scope(kind));
        }
    }
}

pub fn folder_label(choice: &Choice) -> String {
    if choice.folder.is_empty() {
        ROOT_FOLDER.to_owned()
    } else {
        choice.folder.clone()
    }
}

#[derive(Default)]
pub struct LspPopover {
    pub near: Option<Bounds<Pixels>>,
    anchors: [Anchor; 3],
    launch_seen: Option<Bounds<Pixels>>,
}

impl LspPopover {
    pub fn anchor(&self, kind: ServerKind) -> &Anchor {
        let at = ServerKind::ALL.iter().position(|k| *k == kind);
        &self.anchors[at.unwrap_or_default()]
    }
}

impl Shell {
    pub fn open_lsp_popover(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let near = cx.try_global::<LspGlobal>().and_then(|g| g.button.get());
        let popover = LspPopover {
            near,
            ..LspPopover::default()
        };
        self.ask(Dialog::Lsp(popover), window, cx);
    }

    pub fn open_lsp_menu(&mut self, kind: ServerKind, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Dialog::Lsp(popover)) = &self.ops.dialog else {
            return;
        };
        let model = &cx.global::<LspGlobal>().scopes;
        let (Some(anchor), Some(list)) = (popover.anchor(kind).get(), model.list(kind)) else {
            return;
        };
        if self.menu.is_some() {
            return;
        }
        let current = model.current(kind).map(|c| c.path.clone());
        let this = cx.entity().downgrade();
        let pick = |label: String, choice: Option<String>| {
            let this = this.clone();
            let on = choice == current;
            MenuItem::action(label, true, move |_, cx| {
                let choice = choice.clone();
                let _ = this.update(cx, |shell, cx| shell.lsp_choose(kind, choice, cx));
            })
            .checked(on)
        };
        let mut items = Vec::new();
        if list.default.is_none() {
            items.push(pick(all_label(kind).to_owned(), None));
        }
        for choice in &list.items {
            let item = pick(choice.name.clone(), Some(choice.path.clone()));
            items.push(if list.ambiguous(choice) {
                item.shortcut(folder_label(choice))
            } else {
                item
            });
        }
        let menu = cx.new(|cx| ContextMenu::anchored_to(anchor, items, window, cx));
        let subscription = cx.subscribe(&menu, |shell, _, _: &DismissEvent, cx| {
            shell.menu = None;
            cx.notify();
        });
        self.menu = Some((menu, subscription));
        cx.notify();
    }

    pub fn launch_lsp_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.lsp_enabled(cx) {
            self.toggle_lsp(cx);
        }
        let Some(Dialog::Lsp(popover)) = &mut self.ops.dialog else {
            self.open_lsp_popover(window, cx);
            return false;
        };
        let model = &cx.global::<LspGlobal>().scopes;
        let listed = |kind: &ServerKind| model.list(*kind).is_some();
        let Some(kind) = ServerKind::ALL.into_iter().rev().find(listed) else {
            return false;
        };
        let placed = popover.anchor(kind).get();
        if placed.is_none() || std::mem::replace(&mut popover.launch_seen, placed) != placed {
            return false;
        }
        self.open_lsp_menu(kind, window, cx);
        self.menu.is_some()
    }

    pub fn lsp_choose(&mut self, kind: ServerKind, choice: Option<String>, cx: &mut Context<Self>) {
        let g = cx.global_mut::<LspGlobal>();
        g.scopes.touched.insert(kind);
        match choice.clone() {
            Some(path) => g.scopes.chosen.insert(kind, path),
            None => g.scopes.chosen.remove(&kind),
        };
        if let Some(hub) = &g.hub {
            hub.set_scope(kind, g.scopes.scope(kind));
        }
        self.save_lsp(Change::Scope(kind, choice), cx);
        cx.notify();
    }

    pub fn discover_lsp_projects(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        let task = cx.background_spawn({
            let root = root.clone();
            async move { projects::discover(&root) }
        });
        cx.spawn(async move |_, cx| {
            let found = task.await;
            cx.update(|cx| {
                let g = cx.global_mut::<LspGlobal>();
                if g.root.as_deref() != Some(root.as_path()) {
                    return;
                }
                g.scopes.candidates = Some(found);
                if let Some(hub) = g.hub.clone() {
                    g.scopes.apply_all(&hub);
                }
                cx.refresh_windows();
            });
        })
        .detach();
    }

    pub fn save_lsp(&mut self, change: Change, cx: &mut Context<Self>) {
        let (Some(dir), Some(root)) = (self.state_dir.clone(), self.repo.clone()) else {
            return;
        };
        let ticket = lsp_state::save_ticket(&root, &change);
        let task = cx.background_spawn(async move { lsp_state::save(&dir, &root, change, ticket) });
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
}
