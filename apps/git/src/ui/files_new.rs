use gpui::prelude::*;
use gpui::{
    AppContext, ClickEvent, Context, Div, Entity, Pixels, Point, Stateful, Subscription, Window,
    div,
};
use ui_kit_gpui::dialog::{actions, confirm_panel, subtitle};
use ui_kit_gpui::menu::MenuItem;
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};
use ui_kit_gpui::theme::palette;
use ui_kit_gpui::widgets::{button, primary_button};

use super::dialogs::{Dialog, body};
use super::shell::Shell;
use super::tabs::TabKey;
use crate::worktree;

pub struct NewItem {
    pub dir: String,
    pub folder: bool,
    pub name: Entity<TextField>,
    pub error: Option<String>,
    _events: Subscription,
}

fn parent(rel: &str) -> &str {
    rel.rsplit_once('/').map_or("", |(dir, _)| dir)
}

fn shown(dir: &str) -> &str {
    if dir.is_empty() {
        "the repository root"
    } else {
        dir
    }
}

impl Shell {
    fn target_dir(&self, path: &str) -> String {
        let is_dir = self
            .files
            .row_of(path)
            .is_some_and(|i| self.files.rows[i].entry.is_dir);
        if is_dir { path } else { parent(path) }.to_string()
    }

    pub fn files_menu_items(
        &self,
        path: &str,
        cx: &mut Context<Self>,
    ) -> (Vec<MenuItem>, MenuItem) {
        let dir = self.target_dir(path);
        let this = cx.entity().downgrade();
        let new = |label: &'static str, folder: bool| {
            let (this, dir) = (this.clone(), dir.clone());
            MenuItem::action(label, true, move |window, cx| {
                let _ = this.update(cx, |s, cx| s.open_new_item(dir.clone(), folder, window, cx));
            })
        };
        let items = vec![new("New file...", false), new("New folder...", true)];
        let rel = path.trim_end_matches('/').to_string();
        let delete = MenuItem::action("Delete", true, move |window, cx| {
            let permanent = window.modifiers().shift;
            let _ = this.update(cx, |s, cx| {
                s.ask_delete_path(rel.clone(), permanent, window, cx)
            });
        })
        .tooltip(format!(
            "Move to the {}; Shift-click deletes permanently",
            worktree::TRASH
        ));
        (items, delete)
    }

    pub fn new_item_here(&mut self, folder: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.repo.is_none() {
            return;
        }
        let dir = match self.files.sel.clone() {
            Some(sel) => self.target_dir(&sel),
            None => String::new(),
        };
        self.open_new_item(dir, folder, window, cx);
    }

    pub fn open_files_blank_menu(
        &mut self,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (items, _) = self.files_menu_items("", cx);
        self.show_menu(at, items, window, cx);
    }

    fn open_new_item(
        &mut self,
        dir: String,
        folder: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = cx.new(|cx| {
            TextField::new(cx)
                .with_placeholder(if folder { "Folder name" } else { "File name" })
                .with_label("Name")
        });
        let events = cx.subscribe_in(
            &name,
            window,
            |shell, _, e: &TextFieldEvent, w, cx| match e {
                TextFieldEvent::Cancel => {
                    shell.close_overlay(w, cx);
                }
                TextFieldEvent::Changed => {
                    if let Some(Dialog::NewItem(n)) = &mut shell.ops.dialog {
                        n.error = None;
                    }
                    cx.notify();
                }
                TextFieldEvent::Submit => shell.create_item(w, cx),
            },
        );
        let item = NewItem {
            dir,
            folder,
            name,
            error: None,
            _events: events,
        };
        self.ask(Dialog::NewItem(item), window, cx);
    }

    fn create_item(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(root), Some(Dialog::NewItem(n))) = (self.repo.clone(), &mut self.ops.dialog)
        else {
            return;
        };
        let folder = n.folder;
        let created = worktree::join(&n.dir, n.name.read(cx).text()).and_then(|rel| {
            worktree::create(&root, &rel, folder)
                .map(|()| rel.clone())
                .map_err(|e| format!("Could not create {rel}: {e}."))
        });
        let rel = match created {
            Ok(rel) => rel,
            Err(e) => {
                n.error = Some(e);
                cx.notify();
                return;
            }
        };
        self.close_overlay(window, cx);
        self.reveal_created(&rel, folder, cx);
    }

    fn reveal_created(&mut self, rel: &str, folder: bool, cx: &mut Context<Self>) {
        let mut dir = String::new();
        for part in parent(rel).split('/').filter(|p| !p.is_empty()) {
            dir = if dir.is_empty() {
                part.to_string()
            } else {
                format!("{dir}/{part}")
            };
            self.files.open.insert(dir.clone());
            if !self.files.dirs.contains_key(&dir) {
                self.load_dir(dir.clone(), false, cx);
            }
        }
        self.files.sel = Some(rel.to_string());
        self.files.reveal = Some(rel.to_string());
        self.reload_files(cx);
        if !folder {
            self.open_tab(TabKey::File(rel.to_string()), true, cx);
        }
        let kind = if folder { "folder" } else { "file" };
        self.ops.note = Some((format!("Created {kind} {rel}."), false));
        cx.notify();
    }

    pub(super) fn new_item_panel(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let Some(Dialog::NewItem(n)) = &self.ops.dialog else {
            return confirm_panel("new-item-dialog", "");
        };
        let p = palette();
        let kind = if n.folder { "folder" } else { "file" };
        let title = format!("New {kind}");
        let note = format!(
            "Created in {}. Use / in the name to create folders on the way.",
            shown(&n.dir)
        );
        let (field, error) = (n.name.clone(), n.error.clone());
        let initial = self.cancel_focus();
        confirm_panel("new-item-dialog", title)
            .child(subtitle(note))
            .child(body(field))
            .when_some(error, |panel, e| {
                panel.child(body(div().text_color(p.danger_text).child(e)))
            })
            .child(
                actions()
                    .child(
                        button("dialog-cancel", "Cancel", true)
                            .when_some(initial, |b, h| b.track_focus(&h))
                            .on_click(cx.listener(|shell, _: &ClickEvent, window, cx| {
                                shell.close_overlay(window, cx);
                            })),
                    )
                    .child(
                        primary_button("new-item-create", "Create", p.accent, true).on_click(
                            cx.listener(|shell, _: &ClickEvent, window, cx| {
                                shell.create_item(window, cx)
                            }),
                        ),
                    ),
            )
    }
}
