use gpui::{AppContext, Context, Entity, EntityId, Subscription, Window};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};

use crate::env_editor::var_row;
use crate::env_vars::Var;
use crate::env_window::EnvWindow;
use crate::path_env;

pub struct PathEntry {
    pub field: Entity<TextField>,
    _events: Subscription,
}

pub struct PathEdit {
    owner: EntityId,
    pub entries: Vec<PathEntry>,
    pub add: Entity<TextField>,
    _add_events: Subscription,
}

fn entry(text: String, window: &mut Window, cx: &mut Context<EnvWindow>) -> PathEntry {
    let field = cx.new(|cx| TextField::new(cx).with_label("Folder").with_text(text));
    let events = cx.subscribe_in(
        &field,
        window,
        |w: &mut EnvWindow, _, e, window, cx| match e {
            TextFieldEvent::Changed => w.path_changed(cx),
            TextFieldEvent::Submit => w.save(window, cx),
            TextFieldEvent::Cancel => w.request_close(window, cx),
        },
    );
    PathEntry {
        field,
        _events: events,
    }
}

impl EnvWindow {
    pub fn path_row(&self) -> Option<usize> {
        let owner = self.path.as_ref()?.owner;
        self.rows.iter().position(|r| r.value.entity_id() == owner)
    }

    pub fn show_path(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.update(cx, |f, cx| f.set_text("", cx));
        if self.path_row().is_none() {
            self.expand_path(window, cx);
        }
        let anchor = self.path_anchor.clone();
        window.on_next_frame(move |window, cx| {
            anchor.scroll_to(window, cx);
            window.on_next_frame(|window, _| window.refresh());
        });
        cx.notify();
    }

    pub fn expand_path(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let is_path = |w: &Self, i: usize, cx: &mut Context<Self>| {
            w.rows[i]
                .name
                .read(cx)
                .text()
                .trim()
                .eq_ignore_ascii_case("Path")
        };
        let found = (0..self.rows.len()).find(|&i| is_path(self, i, cx));
        let index = match found {
            Some(i) => i,
            None => {
                let var = Var {
                    name: "Path".into(),
                    value: String::new(),
                };
                self.rows.push(var_row(var, window, cx));
                self.rows.len() - 1
            }
        };
        self.toggle_path(index, window, cx);
    }

    pub fn toggle_path(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.path_row() == Some(index) {
            self.path = None;
            return cx.notify();
        }
        let Some(row) = self.rows.get(index) else {
            return;
        };
        let value = row.value.clone();
        let entries = path_env::split(value.read(cx).text())
            .into_iter()
            .map(|e| entry(e, window, cx))
            .collect();
        let add = cx.new(|cx| {
            TextField::new(cx)
                .with_label("Add folder")
                .with_placeholder(r"Folder to add, for example C:\Tools\bin")
        });
        let add_events = cx.subscribe_in(
            &add,
            window,
            |w: &mut EnvWindow, _, e, window, cx| match e {
                TextFieldEvent::Changed => w.changed(cx),
                TextFieldEvent::Submit => w.add_path_entry(window, cx),
                TextFieldEvent::Cancel => w.request_close(window, cx),
            },
        );
        self.path = Some(PathEdit {
            owner: value.entity_id(),
            entries,
            add,
            _add_events: add_events,
        });
        cx.notify();
    }

    fn path_changed(&mut self, cx: &mut Context<Self>) {
        let Some(row) = self.path_row() else {
            return;
        };
        let Some(edit) = &self.path else {
            return;
        };
        let entries: Vec<String> = edit
            .entries
            .iter()
            .map(|e| e.field.read(cx).text().trim().to_owned())
            .collect();
        let joined = path_env::join(&entries);
        self.rows[row]
            .value
            .update(cx, |f, cx| f.set_text(joined, cx));
        self.changed(cx);
    }

    pub fn add_path_entry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(add) = self.path.as_ref().map(|e| e.add.clone()) else {
            return;
        };
        let text = add.read(cx).text().trim().to_owned();
        if text.is_empty() {
            return self.save(window, cx);
        }
        let new = entry(text, window, cx);
        add.update(cx, |f, cx| f.set_text("", cx));
        if let Some(e) = &mut self.path {
            e.entries.push(new);
        }
        self.path_changed(cx);
    }

    pub fn remove_path_entry(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(e) = &mut self.path else {
            return;
        };
        if index < e.entries.len() {
            e.entries.remove(index);
        }
        e.add.update(cx, |f, cx| f.focus(window, cx));
        self.path_changed(cx);
    }

    pub fn move_path_entry(&mut self, index: usize, up: bool, cx: &mut Context<Self>) {
        let Some(e) = &mut self.path else {
            return;
        };
        let other = if up {
            index.checked_sub(1)
        } else {
            Some(index + 1)
        };
        if let Some(other) = other.filter(|&o| o < e.entries.len() && index < e.entries.len()) {
            e.entries.swap(index, other);
        }
        self.path_changed(cx);
    }
}
